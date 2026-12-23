"""Validate a suite CSV locally or correlate a fresh report with PS5Launcher."""
import argparse
import csv
import ftplib
from contextlib import contextmanager
from urllib.parse import urlsplit
from http.client import HTTPConnection, HTTPException
import json
from pathlib import Path
import re
import sys
import time

FIELDS = ("run,version,revision,mode,step,label,result,delivery,active_us,reason,"
          "elapsed_ms,planned_pause_ms,heap_peak_bytes,summary_delivery,total").split(",")


def validate(path, ref=None, revision=None):
    with path.open(encoding="utf-8", newline="") as stream:
        reader = csv.DictReader(stream, strict=True)
        modern = reader.fieldnames == FIELDS + ["profile"]
        if not modern and reader.fieldnames != FIELDS:
            raise ValueError("Cabeçalho de relatório inválido")
        rows = list(reader)
    last = 195 if modern else 180
    if len(rows) not in (15, last):
        raise ValueError("Relatório incompleto")
    first = rows[0]
    if first["total"] != str(len(rows)):
        raise ValueError("Quantidade de etapas divergente")
    if not re.fullmatch(r"[A-Za-z0-9]{6}", first["run"] or "") or (ref and first["run"] != ref):
        raise ValueError("REF divergente")
    if not re.fullmatch(r"[a-f0-9]{40}", first["revision"] or "") or (revision and revision != first["revision"]):
        raise ValueError("Revisão divergente")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[a-zA-Z0-9.-]+)?", first["version"] or ""):
        raise ValueError("Versão inválida")
    mode = first["mode"]
    expected = {"detailed": 4000 * len(rows), "grouped": 4000 * (len(rows) // 15), "silent": 0}
    if mode not in expected or first["planned_pause_ms"] != str(expected[mode]):
        raise ValueError("Modo ou pausas inconsistentes")
    if first["summary_delivery"] not in ("sent", "retry", "failed"):
        raise ValueError("Estado de resumo inválido")
    profile = first.get("profile", "legacy")
    if modern and profile not in ("payload", "native", "host"):
        raise ValueError("Perfil inválido")
    failed, skipped, missed, unsupported = [], [], [], []
    issues = {}
    for step, row in enumerate(rows, last + 1 - len(rows)):
        if None in row or None in row.values() or row["step"] != str(step):
            raise ValueError(f"Sequência ou colunas inválidas na etapa {step}")
        if row.get("profile", "legacy") != profile or any(row[k] != first[k] for k in FIELDS[:4] + FIELDS[10:]):
            raise ValueError("Metadados de execuções diferentes")
        if row["active_us"] and not row["active_us"].isdecimal():
            raise ValueError(f"Duração inválida em {step}")
        if row["result"] not in ("ok", "failed", "skipped", "unsupported") or not row["label"].endswith(" OK"):
            raise ValueError(f"Resultado inválido em {step}")
        if row["delivery"] not in ("none", "group", "summary", "sent", "failed"):
            raise ValueError(f"Entrega inválida em {step}")
        if mode == "detailed" and row["delivery"] not in ("sent", "failed"):
            raise ValueError(f"Aviso ausente em {step}")
        if (row["result"] == "ok") != (row["reason"] == ""):
            raise ValueError(f"Motivo inconsistente em {step}")
        if row["result"] == "unsupported":
            if profile != "payload" or row["reason"] != "UNSUPPORTED DIRECT MEMORY":
                raise ValueError("Recurso indisponível sem perfil compatível")
            unsupported.append(step)
        if row["result"] != "ok" or row["delivery"] == "failed":
            issues[str(step)] = dict(result=row["result"], reason=row["reason"],
                                     missed=row["delivery"] == "failed")
        if row["delivery"] == "failed":
            missed.append(step)
        if row["result"] == "skipped":
            skipped.append(step)
        elif row["result"] == "failed" or row["delivery"] == "failed":
            failed.append(step)
    if unsupported:
        # Before 1.7.0 a full run reported step 182 as ok without a measurement.
        release = tuple(map(int, re.match(r"(\d+)\.(\d+)", first["version"]).groups()))
        expected_ids = [182] if len(rows) == 15 else list(range(136, 141)) + [182] * (release >= (1, 7))
        # A failed thread join blocks every later step, including these ones.
        blocked = {step for step in skipped if failed and failed[0] < step}
        expected_ids = [step for step in expected_ids if step not in blocked]
        if unsupported != expected_ids or any(r["result"] != "ok" for r in rows
                                              if r["step"] in ("183", "184", "185") and int(r["step"]) not in blocked):
            raise ValueError("Diagnóstico de capacidades inconsistente")
    return dict(profile=profile, unsupported=unsupported, ref=first["run"], version=first["version"], revision=first["revision"],
                mode=mode, total=len(rows), ok=len(rows)-len(set(failed + skipped + unsupported)),
                failed=failed, skipped=skipped, missed=missed, issues=issues,
                elapsed_ms=int(first["elapsed_ms"]) if first["elapsed_ms"] else None,
                planned_pause_ms=int(first["planned_pause_ms"]),
                peak_bytes=int(first["heap_peak_bytes"]), summary_delivery=first["summary_delivery"])


def compare(current, baseline):
    """Compare issue states by stable step ID without changing the exit code."""
    if (current["mode"], current["total"]) != (baseline["mode"], baseline["total"]):
        raise ValueError("A comparação exige o mesmo modo e a mesma quantidade de etapas")
    before, after = baseline["issues"], current["issues"]
    shared = before.keys() & after.keys()
    elapsed = None
    if current["elapsed_ms"] is not None and baseline["elapsed_ms"] is not None:
        elapsed = current["elapsed_ms"] - baseline["elapsed_ms"]
    return dict(baseline_profile=baseline["profile"], baseline_ref=baseline["ref"], baseline_revision=baseline["revision"],
                new=sorted(map(int, after.keys() - before.keys())),
                resolved=sorted(map(int, before.keys() - after.keys())),
                persistent=sorted(int(k) for k in shared if before[k] == after[k]),
                changed=sorted(int(k) for k in shared if before[k] != after[k]),
                summary_before=baseline["summary_delivery"], elapsed_delta_ms=elapsed)


def launcher(host, path):
    # Only GET endpoints. No PIN, process control or file transfer.
    conn = HTTPConnection(host, timeout=4)
    try:
        conn.request("GET", path)
        response = conn.getresponse()
        if response.status != 200:
            raise ValueError(f"PS5Launcher HTTP {response.status}")
        return json.loads(response.read(1024 * 1024))
    finally:
        conn.close()


@contextmanager
def console_ftp(host, port):
    # Use the same console as the launcher and the existing anonymous service.
    with ftplib.FTP(timeout=8) as ftp:
        ftp.connect(urlsplit("//" + host).hostname, port)
        ftp.login()
        yield ftp


def report_ids(ftp):
    ids = set()

    def collect(line):
        match = re.search(r"(?:^|\s)rust-suite-([A-Za-z0-9]{6})$", line)
        if match:
            ids.add(match[1])

    ftp.retrlines("LIST /user/temp", collect)
    return ids


def fetch_report(ftp, root, run):
    if not re.fullmatch(r"[A-Za-z0-9]{6}", run):
        raise ValueError("REF inválida")
    name = "rust-suite-" + run
    data = bytearray()

    def append(block):
        if len(data) + len(block) > 128 * 1024:
            raise ValueError("CSV maior que o limite esperado")
        data.extend(block)

    ftp.retrbinary(f"RETR /user/temp/{name}/report.csv", append)
    directory = root / name
    directory.mkdir(exist_ok=False)
    pending = directory / "pending"
    with pending.open("xb") as stream:
        stream.write(data)
    pending.rename(directory / "report.csv")


def watch(root, host, timeout, ref=None, revision=None, get=launcher, ftp_port=None):
    if not root.is_dir():
        raise ValueError("Informe a pasta que espelha /user/temp")
    def reports():
        return set(root.glob("rust-suite-??????/report.csv"))
    seen = reports()
    if ftp_port:
        with console_ftp(host, ftp_port) as ftp:
            previous = report_ids(ftp)
    events = get(host, "/api/events?after=0")["events"]
    cursor = max((event["id"] for event in events), default=0)
    deadline = time.monotonic() + timeout
    observed = False
    print("Monitor pronto. Inicie suite.elf pelo PS5Launcher.", file=sys.stderr)
    while time.monotonic() < deadline:
        state = get(host, "/api/status")
        payload = next((p for p in state["payloads"] if p["name"] == "suite.elf"), None)
        running = payload and payload["state"] == "running"
        observed |= bool(running)
        if not observed:
            for event in get(host, f"/api/events?after={cursor}")["events"]:
                if event["id"] <= cursor:
                    continue
                cursor = event["id"]
                # PS5Launcher 0.2.0 reports very short runs as warnings.
                started = event["level"] == "info" and event["message"].startswith("suite.elf iniciado (PID ")
                finished = (event["level"] in ("info", "warning")
                            and event["message"] == "suite.elf foi executado e já terminou.")
                if started or finished:
                    observed = True
        if ftp_port:
            if not (observed and payload and payload["state"] == "stopped"):
                time.sleep(1)
                continue
            with console_ftp(host, ftp_port) as ftp:
                new = report_ids(ftp) - previous
                if ref:
                    new &= {ref}
                if len(new) != 1:
                    raise ValueError("Esperado um único relatório novo no FTP do PS5")
                fetch_report(ftp, root, new.pop())
            ftp_port = None
        fresh = reports() - seen
        if ref:
            fresh = {p for p in fresh if p.parent.name == "rust-suite-" + ref}
        if not observed:
            seen.update(fresh)
        if len(fresh) > 1:
            raise ValueError("Vários relatórios novos. Confira a REF na TV e valide o arquivo específico.")
        if observed and payload and payload["state"] == "stopped" and fresh:
            path = fresh.pop()
            result = validate(path, path.parent.name[-6:], revision)
            result.update(firmware=state["firmware"], report=str(path))
            return result
        time.sleep(1)
    raise TimeoutError("Sem execução confirmada e CSV novo completo dentro do prazo")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--file", type=Path)
    source.add_argument("--watch", type=Path)
    parser.add_argument("--launcher", help="host:porta do PS5Launcher, por exemplo 192.168.1.177:8744")
    parser.add_argument("--ftp-port", type=int, help="Porta FTP anônima do console para obter somente o CSV da execução")
    parser.add_argument("--timeout", type=int, default=900)
    parser.add_argument("--ref")
    parser.add_argument("--revision")
    parser.add_argument("--baseline", type=Path, help="CSV anterior do mesmo modo e conjunto de etapas")
    args = parser.parse_args()
    if args.ftp_port is not None and (not args.watch or not 1 <= args.ftp_port <= 65535):
        parser.error("--ftp-port requer --watch e uma porta de 1 a 65535")
    if args.watch and not args.launcher:
        parser.error("--watch requer --launcher")
    try:
        baseline = validate(args.baseline) if args.baseline else None
        result = (validate(args.file, args.ref, args.revision) if args.file else
                  watch(args.watch, args.launcher, args.timeout, args.ref, args.revision, ftp_port=args.ftp_port))
        if baseline is not None:
            result["comparison"] = compare(result, baseline)
    except (ValueError, OSError, EOFError, ftplib.Error, HTTPException, csv.Error, KeyError, TypeError) as error:
        print(f"Validação inconclusiva. {error}", file=sys.stderr)
        return 2
    print(json.dumps(result, ensure_ascii=False))
    return int(bool(result["failed"] or result["skipped"] or result["summary_delivery"] == "failed"))


if __name__ == "__main__":
    sys.exit(main())
