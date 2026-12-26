# Investigação do Alocador — Hipóteses Experimentais Priorizadas

- **Perspectivas**: `ps5-memory`, `ps5-cpu`, `ps5-architect`
- **Escopo**: registro documental de hipóteses verificáveis (zero alterações em `PS5_PayloadSDK` ou `PS5_VulkanTemplate` nesta etapa; nenhuma otimização declarada aprovada sem A/B).

## 1. Priorização (mudanças locais de baixo risco antes de alterações globais)

| Ordem | Hipótese | Localização verificada | Custo / Risco | Menor experimento discriminante | Critério de refutação |
|---|---|---|---|---|---|
| **1 (Local)** | **Reutilização de `Vec<Pass>` em `meter.name`** | `PS5_VulkanTemplate/rust/crates/app/src/run.rs:680` e `metrics/mod.rs:197` | Muito baixo / Muito baixo | Trocar assinatura para aceitar iterador/slice ou reutilizar `Vec<Pass>` em `Meter` e contar alocações/quadro no hot path | Se alocações/quadro no loop já forem > 50 por outra causa ou delta CPU p99 < ruído |
| **2 (Local)** | **Cache de metadados de renderização** (evitar reconstruir `Vec<Pass>`, descritores de passe e strings de HUD a cada quadro) | `run.rs:676-682`, `metrics/hud.rs`, `denoise.rs:220` (`words: Vec<u32>` alocado a cada `over_time`!) | Baixo / Baixo | Substituir `words: Vec<u32>` em `denoise.rs:220` por array fixo `[u32; 19]` na stack e cachear `passes` por amostra | Se a eliminação das alocações não reduzir `cpu_ns` p99 nem o contador de alocações por quadro |
| **3 (Local)** | **Reserva antecipada de capacidade (`Vec::with_capacity` / `try_reserve_exact`)** | `bench.rs`, `metrics/mod.rs`, `PS5_PayloadSDK/rust/ps5-platform/src/heap.rs:21` | Baixo / Muito baixo | Pré-reservar séries/frames com base em `Protocol::length()` antes do aquecimento (zero realocações durante quadros medidos) | Se picos de `cpu_ns` durante captura não correlacionarem com crescimento de `Series`/`Vec` |
| **4 (Subsistema)** | **Arena por frame (linear bump allocator resetado após fence)** | `PerfKit` futuro (`19-ALLOC`) / cargas de gravação | Médio / Baixo | Medir alocação transiente de frame em carga com alto volume de comandos/textos vs `Ps5Heap` | Se taxa de alocações temporárias < 10/quadro em cenas reais |
| **5 (Subsistema)** | **Pool de objetos de tamanho fixo** (eventos de trace, descriptors temporários, nós de job) | `PerfKit` (`perfkit-core::LightCollector` já usa arrays fixos pré-alocados sem heap) | Médio / Baixo | Validar `dropped_events == 0` e `0` alocações dinâmicas em `LIGHT` e `FULL` sob 15 min de soak | Se consumo fixo de RAM exceder orçamento do payload (~54 MiB livres) |
| **6 (Global — última prioridade)** | **Realocação especializada em `Ps5Heap` (`GlobalAlloc::realloc` -> `ps5_heap_realloc`)** | `PS5_PayloadSDK/rust/ps5-platform/src/heap.rs:51-60` vs `platform/src/heap.c:331` (`mspace_realloc`) | Médio / **Médio–Alto** (`mspace_realloc` não garante over-alignment `> 16 B`; exige guarda `if layout.align() <= 16` + fallback alloc/copy) | Benchmark A/B isolado no PS5 medindo crescimento de buffers (1 KiB -> 16 MiB), `HeapStats::{mapped_bytes, in_use_bytes, peak_bytes}` e `cpu_ns` p50/p99 | Se realocações representarem < 1% do tempo CPU real ou aumentarem `mapped_bytes`/fragmentação de segmentos |

## 2. Achado adicional relevante (estático)

Durante a inspeção de `denoise.rs:220`, verificou-se que `Denoiser::over_time` aloca um `Vec<u32>` de 19 elementos na heap (`let mut words: Vec<_> = ...`) **a cada chamada — 4 alocações + 4 frees por quadro em `orbitalstation.extreme`** apenas para montar 76 bytes de push constants! Esse é um exemplo concreto de por que mudanças locais simples (usar `[u32; 19]` na stack) devem preceder qualquer modificação no alocador global `Ps5Heap`.
