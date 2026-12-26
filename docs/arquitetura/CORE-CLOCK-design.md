# CORE-CLOCK — Arquitetura de Relógio de Alta Resolução (R34)

- **Etapa**: `CORE-CLOCK` (`feature/perf-clock`)
- **Perspectiva**: `ps5-cpu` / `ps5-architect`
- **Status PS5**: Contrato implementado e testado no host; **validação física no PS5 pendente de hardware**.

## 1. Motivação (Achado R34)

Conforme `PS5_Vulkan/docs/HARDWARE_FINDINGS.md:3259-3266` (10.000 chamadas no console):

| Primitiva | Latência medida (R34) | Observações |
|---|---|---|
| `clock_gettime(CLOCK_MONOTONIC)` | **20,3 µs** | Entrada no kernel a cada chamada; atualmente usado por `PS5_VulkanTemplate/rust/crates/ps5/src/console.rs:197` (~10+ chamadas/quadro -> ~200 µs potenciais/quadro). |
| `sceKernelReadTsc` | **11,8 ns** | ~1.720x menor latência que `clock_gettime`; frequência observada em R34: `1.596.300.232 Hz` (32.167.462 ticks em 20,150 ms). |
| `sceKernelGetProcessTimeCounter` | **12,1 ns** | Contador de tempo do processo em userspace (~1.678x mais rápido que `clock_gettime`). |
| Mutex sem contenção | **16,3 ns** | Referência de escala para hot path. |

## 2. Análise técnica dos fatores de confiabilidade

| Fator | `clock_gettime(CLOCK_MONOTONIC)` | `sceKernelGetProcessTimeCounter` | `sceKernelReadTsc` |
|---|---|---|---|
| **Frequência real** | Fixa (`1_000_000_000 Hz`, ns) | Consultar `sceKernelGetProcessTimeCounterFrequency` / calibrar | Consultar `sceKernelGetTscFrequency` / calibrar (`~1,596 GHz` em R34; nunca assumir constante fixa entre modelos Fat/Slim/Pro) |
| **Conversão para ns** | Identidade (`1:1`) | `TickConverter` em `u128` (`floor(delta * 1e9 / freq_hz)`) — sem overflow de `u64` | `TickConverter` em `u128` — sem overflow mesmo em décadas de uptime |
| **Monotonicidade** | Garantida pelo kernel | Requer verificação em hardware sob carga | Requer verificação de `invariant TSC` e sincronização entre CCXs/núcleos Zen 2 |
| **Estabilidade entre núcleos & migração de thread** | Segura | A validar no console (thread ping-pong entre núcleos) | A validar no console (risco de skew entre núcleos se `TSC` não for sincronizado entre CCXs) |
| **Overflow / Wraparound** | 64-bit ns (>584 anos) | 64-bit ticks (>360 anos a 1,6 GHz); `TickConverter` suporta máscaras `1..=64` bits | 64-bit ticks; `TickConverter` rejeita inversão quando `allow_wrap = false` |
| **Ordenação para medições curtas** | Syscall serializa implicitamente | Pode sofrer reordenação fora-de-ordem (OoO) no pipeline Zen 2; exige barreira leve (`lfence` antes/depois em microbenchmarks sub-µs) | Exige `lfence` + `rdtsc` ou `rdtscp` para spans curtos (<1 µs) |
| **Compatibilidade Título vs Payload** | Confirmada em ambos | A validar separadamente em Título e Payload | A validar separadamente em Título e Payload |

## 3. Política conservadora implementada (`perfkit-clock`)

- `select_ps5_clock(candidates, is_payload)` **nunca promove** `Ps5ReadTsc` ou `Ps5ProcessTimeCounter` apenas por menor latência.
- Promoção exige simultaneamente: `hardware_validated == true`, `cross_core_monotonic_verified == true`, `thread_migration_verified == true`, `frequency_hz > 0`, e compatibilidade explícita com o perfil (`title_compatible` / `payload_compatible`).
- Caso contrário, retorna `ClockSource::Ps5ClockGettimeMonotonic` com `ClockReliability::ConservativeFallback`.
- O relógio do `PS5_VulkanTemplate` **não foi alterado nesta etapa**.

## 4. Plano de validação física futura no PS5

Quando o console estiver disponível, executar sonda comparativa (Título e Payload):
1. Medir frequência reportada vs `clock_gettime` em janelas de 20 ms, 100 ms e 1 s (`calibrate_counter`).
2. Teste de migração entre threads/núcleos (8 threads, 100.000 leituras pareadas) verificando zero inversões (`delta < 0`).
3. Teste de estabilidade sob carga GPU/CPU (15 min) verificando ausência de drift térmico/DVFS.
4. Somente após aprovação, habilitar backend rápido via feature/config explícita e rodar A/B alternado contra `clock_gettime`.
