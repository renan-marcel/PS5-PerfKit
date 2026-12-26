# 05 · TRACE — Runtime `no_std` de Tracing Lock-Free

## 1. Arquitetura do caminho quente (`perfkit-trace`)

- **Buffer circular por produtor (`ProducerRing<CAPACITY, SUMMARY_SLOTS>`)**:
  - SPSC (*Single Producer, Single Consumer*) sem locks, sem heap e sem serialização textual no hot path.
  - Cursores `write_pos` e `read_pos` alinhados em linha de cache (`#[repr(align(64))]`) para eliminar *false sharing* entre o produtor (loop de quadro / worker) e o drenador.
  - Registro binário fixo `TraceRecord` (40 bytes, alinhamento 8) com `sequence`, `timestamp_ticks`, `value`, `frame`, `task_id`, `producer_id`, `name_id`, `slot` e `kind`.
- **Dicionário de nomes estáticos (`StaticNameTable`)**: IDs `u16` registrados fora do hot path.
- **Três modos**:
  - `TraceMode::Off`: retorno imediato sem escrita em anel nem contadores.
  - `TraceMode::Summary`: atualiza apenas `SummaryBucket` (`count`, `sum`, `max`) sem ocupar o ring buffer.
  - `TraceMode::Full`: grava `TraceRecord` completo + atualiza `SummaryBucket`.
- **Isolamento de falhas**: consumidor lento (`FullDropped`) ou desconectado (`Disconnected`) incrementa `dropped` declarado e retorna imediatamente — **nunca bloqueia nem derruba o jogo**.

## 2. Investigação do custo de escrita do profiler (R33–R36 do `PS5_Vulkan`)

- Em `PS5_Vulkan/docs/HARDWARE_FINDINGS.md:3259-3266` (R34): qualquer entrada no kernel no PS5 custa **~20,3 µs** (`clock_gettime`, `getpid`, `write`), enquanto uma leitura userspace (`sceKernelReadTsc` / `sceKernelGetProcessTimeCounter`) custa **~12 ns** e operações atômicas/mutex sem contenção custam **~16 ns**.
- Portanto, o runtime `perfkit-trace`:
  1. **Nunca faz syscall ou I/O no `push()`** — toda drenagem e persistência ocorre fora da região medida.
  2. Grava `timestamp_ticks` brutos na unidade do backend de relógio (adiando a conversão `u128` para o drenador/host).
  3. Quando validado fisicamente no PS5 (`CORE-CLOCK`), permite substituir `clock_gettime` (~20,3 µs) por contador userspace (~12 ns) mantendo `TraceRecord` inalterado.
