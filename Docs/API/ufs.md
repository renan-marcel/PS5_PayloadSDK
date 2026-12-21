# C · libufs

[Referência do SDK](../Referencia.md)

O primeiro argumento das operações de disco é o contexto uufsd. Os nomes de parâmetros omitidos no cabeçalho vêm das definições locais. Escritas modificam a imagem. Teste com cópias descartáveis.

## libufs.h

### `struct uufsd`

```c
struct uufsd {
	const char *d_name;
	int d_ufs;
	int d_fd;
	long d_bsize;
	ufs2_daddr_t d_sblock;
	struct csum *d_sbcsum;
	caddr_t d_inoblock;
	ino_t d_inomin;
	ino_t d_inomax;
	union {
		struct fs d_fs;
		char d_sb[MAXBSIZE];
	} d_sbunion;
	union {
		struct cg d_cg;
		char d_buf[MAXBSIZE];
	} d_cgunion;
	int d_ccg;
	int d_lcg;
	const char *d_error;
	int d_mine;
#define	d_fs	d_sbunion.d_fs
#define	d_sb	d_sbunion.d_sb
#define	d_cg	d_cgunion.d_cg
};
```

`d_name`, `d_fd` e `d_ufs` identificam imagem, descritor e versão. `d_bsize` mede o bloco. `d_sblock`, `d_sbcsum` e `d_sbunion` descrevem o superbloco. `d_inoblock` guarda inodes entre `d_inomin` e `d_inomax`. `d_cgunion`, `d_ccg` e `d_lcg` mantêm o grupo e os índices de leitura. `d_error` guarda o diagnóstico e `d_mine` o controle de recursos próprios.

[Fonte · libufs/libufs.h L40](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L40)

### `bread`

```c
ssize_t bread(struct uufsd *disk, ufs2_daddr_t blockno, void *data, size_t size);
```

Lê no disco o bloco indicado para o buffer de saída com tamanho em bytes. Retorna quantidade lida ou -1.

[Fonte · libufs/libufs.h L102](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L102) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/block.c#L50)

### `bwrite`

```c
ssize_t bwrite(struct uufsd *disk, ufs2_daddr_t blockno, const void *data, size_t size);
```

Grava no bloco indicado os bytes do buffer de entrada. Retorna quantidade gravada ou -1.

[Fonte · libufs/libufs.h L103](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L103) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/block.c#L97)

### `berase`

```c
int berase(struct uufsd *disk, ufs2_daddr_t blockno, ufs2_daddr_t size);
```

Apaga a faixa indicada por início e extensão no disco.

[Fonte · libufs/libufs.h L104](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L104) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/block.c#L189)

### `cgballoc`

```c
ufs2_daddr_t cgballoc(struct uufsd *disk);
```

Reserva bloco no grupo atual e retorna o endereço ou zero.

[Fonte · libufs/libufs.h L109](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L109) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L49)

### `cgbfree`

```c
int cgbfree(struct uufsd *disk, ufs2_daddr_t bno, long size);
```

Devolve o bloco indicado com o tamanho informado e grava o grupo. Retorna zero ou -1.

[Fonte · libufs/libufs.h L110](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L110) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L74)

### `cgialloc`

```c
ino_t cgialloc(struct uufsd *disk);
```

Aloca inode no grupo atual e devolve seu número ou zero.

[Fonte · libufs/libufs.h L111](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L111) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L135)

### `cgread`

```c
int cgread(struct uufsd *disk);
```

Lê o próximo grupo e avança o índice. Retorna 1 em sucesso, 0 no fim ou -1 em erro.

[Fonte · libufs/libufs.h L112](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L112) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L180)

### `cgread1`

```c
int cgread1(struct uufsd *disk, int c);
```

Lê o grupo do índice fornecido. Retorna 1 em sucesso, 0 no fim ou -1 em erro.

[Fonte · libufs/libufs.h L113](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L113) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L186)

### `cgwrite`

```c
int cgwrite(struct uufsd *disk);
```

Grava o último grupo lido. Retorna zero ou -1.

[Fonte · libufs/libufs.h L114](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L114) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L205)

### `cgwrite1`

```c
int cgwrite1(struct uufsd *disk, int c);
```

Grava o grupo no índice informado. Retorna zero ou -1.

[Fonte · libufs/libufs.h L115](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L115) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/cgroup.c#L211)

### `getino`

```c
int getino(struct uufsd *disk, void **dino, ino_t inode, int *mode);
```

Localiza o `inode` pelo número e preenche o ponteiro e o tipo de saída. O buffer pertence ao disco.

[Fonte · libufs/libufs.h L120](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L120) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/inode.c#L49)

### `putino`

```c
int putino(struct uufsd *disk);
```

Persiste o bloco de inodes mantido no disco em memória.

[Fonte · libufs/libufs.h L121](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L121) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/inode.c#L105)

### `sbread`

```c
int sbread(struct uufsd *disk);
```

Lê o superbloco e inicializa as informações do sistema de arquivos.

[Fonte · libufs/libufs.h L126](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L126) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/sblock.c#L50)

### `sbwrite`

```c
int sbwrite(struct uufsd *disk, int all);
```

Grava o superbloco. O segundo argumento controla a atualização das cópias.

[Fonte · libufs/libufs.h L127](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L127) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/sblock.c#L124)

### `ufs_disk_close`

```c
int ufs_disk_close(struct uufsd *disk);
```

Fecha o descritor e libera recursos próprios do contexto.

[Fonte · libufs/libufs.h L132](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L132) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/type.c#L56)

### `ufs_disk_fillout`

```c
int ufs_disk_fillout(struct uufsd *disk, const char *name);
```

Inicializa o contexto pelo nome e lê o superbloco.

[Fonte · libufs/libufs.h L133](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L133) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/type.c#L77)

### `ufs_disk_fillout_blank`

```c
int ufs_disk_fillout_blank(struct uufsd *disk, const char *name);
```

Inicializa a estrutura pelo nome sem ler o superbloco.

[Fonte · libufs/libufs.h L134](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L134) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/type.c#L90)

### `ufs_disk_write`

```c
int ufs_disk_write(struct uufsd *disk);
```

Solicita acesso de escrita para o contexto aberto.

[Fonte · libufs/libufs.h L135](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L135) · [Implementação](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/type.c#L179)

### `ffs_clrblock`

```c
void ffs_clrblock(struct fs *, u_char *, ufs1_daddr_t);
```

Limpa no mapa os bits do bloco indicado.

[Fonte · libufs/libufs.h L140](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L140) · Declaração sem corpo local identificado

### `ffs_clusteracct`

```c
void ffs_clusteracct(struct fs *, struct cg *, ufs1_daddr_t, int);
```

Atualiza a contabilidade de agrupamentos conforme o bloco e o incremento.

[Fonte · libufs/libufs.h L141](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L141) · Declaração sem corpo local identificado

### `ffs_fragacct`

```c
void ffs_fragacct(struct fs *, int, int32_t [], int);
```

Atualiza o vetor de contagens de fragmentos conforme mapa e incremento.

[Fonte · libufs/libufs.h L142](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L142) · Declaração sem corpo local identificado

### `ffs_isblock`

```c
int ffs_isblock(struct fs *, u_char *, ufs1_daddr_t);
```

Verifica se o bloco está inteiramente livre no mapa.

[Fonte · libufs/libufs.h L143](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L143) · Declaração sem corpo local identificado

### `ffs_isfreeblock`

```c
int ffs_isfreeblock(struct fs *, u_char *, ufs1_daddr_t);
```

Verifica se todos os bits do bloco estão limpos no mapa.

[Fonte · libufs/libufs.h L144](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L144) · Declaração sem corpo local identificado

### `ffs_setblock`

```c
void ffs_setblock(struct fs *, u_char *, ufs1_daddr_t);
```

Marca no mapa os bits do bloco indicado.

[Fonte · libufs/libufs.h L145](https://github.com/renan-marcel/PS5_PayloadSDK/blob/main/libufs/libufs.h#L145) · Declaração sem corpo local identificado
