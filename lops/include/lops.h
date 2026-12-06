/* LOPS: Low-latency Optimized Plugin Standard, ABI versao 2 (a versao 1 continua valida: o host le so o prefixo da v1 quando abi == 1).
 * Cabecalho para plugins escritos em C/C++. Deve coincidir com lops/src/lib.rs (um teste confere
 * tamanhos e deslocamentos). Veja docs/LOPS.md.
 *
 * Modulo = ELF aarch64 (hardfloat), ponto de entrada = lops_entry. Plugins em C compilam com
 * -ffreestanding -fno-exceptions -fno-rtti, sem libc: memoria vem de HostApi.alloc.
 */
#ifndef LOPS_H
#define LOPS_H

#include <stddef.h>
#include <stdint.h>

#define LOPS_ABI_VERSION 2u
#define LOPS_ABI_V1 1u
#define LOPS_MAX_BLOCK   256u

#define LOPS_PARAM_STEPPED 1u /* parametro inteiro (liga/desliga, escolha em lista) */

/* Codigos de erro de load_asset (0 = ok). */
#define LOPS_ASSET_UNSUPPORTED 1
#define LOPS_ASSET_BAD_DATA    2
#define LOPS_ASSET_NO_MEMORY   3
#define LOPS_ASSET_BAD_INDEX   4

/* Funcoes do host: o plugin nao chama o kernel diretamente. (40 bytes) */
typedef struct LopsHost {
    uint32_t abi;
    void *(*alloc)(size_t size, size_t align);
    void (*free)(void *ptr, size_t size, size_t align);
    void (*log)(const uint8_t *msg, size_t len);
    uint64_t (*uptime_us)(void);
} LopsHost;

/* Strings: UTF-8 terminadas em NUL. (32 bytes) */
typedef struct LopsParam {
    const char *name;
    const char *unit;
    float min, max, def;
    uint32_t flags;
} LopsParam;

/* (16 bytes) */
typedef struct LopsAsset {
    const char *name;
    const char *ext; /* sem ponto, ex.: "nbn" */
} LopsAsset;

/* (96 bytes na v2; os 88 primeiros sao a v1) */
typedef struct LopsDesc {
    uint32_t abi;
    uint32_t version;
    const char *id; /* "com.autor.nome", unico e estavel */
    const char *name;
    const char *vendor;
    const char *license;
    uint32_t n_params;
    const LopsParam *params;
    uint32_t n_assets;
    const LopsAsset *assets;
    uint32_t block;   /* bloco exigido; 0 = qualquer ate LOPS_MAX_BLOCK */
    uint32_t latency; /* amostras */
    uint32_t flags;
    /* ---- so na ABI v2 (o host le se abi >= 2) ---- */
    uint32_t n_blocks;      /* 0 = nao declara (vale a regra da v1) */
    const uint32_t *blocks; /* tamanhos de bloco aceitos na criacao; o host recusa os outros */
} LopsDesc;

/* (88 bytes na v2; os 80 primeiros sao a v1) */
typedef struct LopsPlugin {
    uint32_t abi;
    const LopsDesc *desc;
    void *(*create)(const LopsHost *host, float sample_rate, uint32_t max_block);
    void (*destroy)(void *inst);
    void (*set_param)(void *inst, uint32_t index, float value); /* value dentro de min..max */
    float (*get_param)(void *inst, uint32_t index);
    int32_t (*load_asset)(void *inst, uint32_t index, const uint8_t *data, size_t len);
    void (*reset)(void *inst);
    void (*process)(void *inst, const float *in, float *out, uint32_t n); /* in e out NAO se sobrepoem */
    size_t (*memory)(void *inst);
    /* ---- so na ABI v2 (o host le se abi >= 2) ---- */
    /* Latencia atual da instancia, em amostras da taxa do plugin; NULL = vale desc->latency. */
    uint32_t (*get_latency)(void *inst);
} LopsPlugin;

/* Ponto de entrada do modulo (e_entry do ELF). */
const LopsPlugin *lops_entry(void);

#endif
