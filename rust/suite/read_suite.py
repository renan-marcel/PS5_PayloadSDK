"""Validate a suite CSV locally or correlate a fresh report with PS5Launcher."""
import argparse
import csv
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
        if reader.fieldnames != FIELDS:
            raise ValueError("Cabeçalho de relatório inválido")
        rows = list(reader)
    if len(rows) not in (15, 180):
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
    failed, skipped, missed = [], [], []
    for step, row in enumerate(rows, 181 - len(rows)):
        if None in row or None in row.values() or row["step"] != str(step):
            raise ValueError(f"Sequência ou colunas inválidas na etapa {step}")
        if any(row[k] != first[k] for k in FIELDS[:4] + FIELDS[10:]):
            raise ValueError("Metadados de execuções diferentes")
        if row["active_us"] and not row["active_us"].isdecimal():
            raise ValueError(f"Duração inválida em {step}")
        if row["result"] not in ("ok", "failed", "skipped") or not row["label"].endswith(" OK"):
            raise ValueError(f"Resultado inválido em {step}")
        if row["delivery"] not in ("none", "group", "summary", "sent", "failed"):
            raise ValueError(f"Entrega inválida em {step}")
        if mode == "detailed" and row["delivery"] not in ("sent", "failed"):
            raise ValueError(f"Aviso ausente em {step}")
        if (row["result"] == "ok") != (row["reason"] == ""):
            raise ValueError(f"Motivo inconsistente em {step}")
        if row["delivery"] == "failed":
            missed.append(step)
        if row["result"] == "skipped":
            skipped.append(step)
        elif row["result"] == "failed" or row["delivery"] == "failed":
            failed.append(step)
    return dict(ref=first["run"], version=first["version"], revision=first["revision"],
                mode=mode, total=len(rows), ok=len(rows)-len(failed)-len(skipped),
                failed=failed, skipped=skipped, missed=missed,
                elapsed_ms=int(first["elapsed_ms"]) if first["elapsed_ms"] else None,
                planned_pause_ms=int(first["planned_pause_ms"]),
                peak_bytes=int(first["heap_peak_bytes"]), summary_delivery=first["summary_delivery"])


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


def watch(root, host, timeout, ref=None, revision=None, get=launcher):
    if not root.is_dir():
        raise ValueError("Informe a pasta que espelha /user/temp")
    def reports():
        return set(root.glob("rust-suite-??????/report.csv"))
    seen = reports()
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
                if event["level"] == "info" and event["message"].startswith(
                        ("suite.elf iniciado (PID ", "suite.elf foi executado e já terminou.")):
                    observed = True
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
    parser.add_argument("--timeout", type=int, default=900)
    parser.add_argument("--ref")
    parser.add_argument("--revision")
    args = parser.parse_args()
    if args.watch and not args.launcher:
        parser.error("--watch requer --launcher")
    try:
        result = (validate(args.file, args.ref, args.revision) if args.file else
                  watch(args.watch, args.launcher, args.timeout, args.ref, args.revision))
    except (ValueError, OSError, HTTPException, csv.Error, KeyError, TypeError) as error:
        print(f"Validação inconclusiva. {error}", file=sys.stderr)
        return 2
    print(json.dumps(result, ensure_ascii=False))
    return int(bool(result["failed"] or result["skipped"] or result["summary_delivery"] == "failed"))


if __name__ == "__main__":
    sys.exit(main())
