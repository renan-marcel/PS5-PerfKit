# Relatório Consolidado — Primeiro Marco Funcional do PS5-PerfKit

- **Etapas concluídas no host**: `01-BASE`, `02-CORE`, `CORE-CLOCK`, `03-DATA`, `04-IMPORT`, `08-PACE`, `11-AB`
- **Validação física no PS5**: registrada como **`pendente`** em todas as etapas até disponibilidade do console (evidências reais existentes de PS5 Fat FW 13.60 foram revalidadas no host)
- **Repositórios irmãos**: `PS5_PayloadSDK` (`30617ca3`), `PS5_Vulkan` (`67563915`) e `PS5_VulkanTemplate` (`d8ea5583`) permaneceram **100% inalterados**
- **Merges automáticos**: **nenhum** (`main` permanece em `4db7821`)

---

## 1. Arquitetura efetivamente implementada

```text
PS5-PerfKit (C:\Dev\ps5_perfkit)
├── Cargo.toml                         (Workspace Rust edition 2024, MSRV 1.85)
├── LICENSE-MIT / LICENSE-APACHE / LICENSE-GPL-3.0 / THIRD_PARTY_NOTICES.md
├── crates/
│   ├── perfkit-core/                  (#![no_std], MIT OR Apache-2.0, OFF/LIGHT/FULL, ABI v1, LightCollector zero-alloc)
│   ├── perfkit-clock/                 (#![no_std] opcional std, MIT OR Apache-2.0, TickConverter u128, calibrador, fallback PS5 conservador + clock_bench)
│   ├── perfkit-ffi/                   (MIT OR Apache-2.0, C11/C++20 ABI opcional via feature `c-abi`, include/perfkit.h, build FreeBSD no_std)
│   ├── perfkit-protocol/              (MIT OR Apache-2.0, contrato `perfkit-session-1`, validação, limites, domínios de relógio)
│   ├── perfkit-benchmark/             (MIT OR Apache-2.0, importador clean-room `ps5vk-benchmark-2` com SHA-256, paridade CSV e catálogo sem sobrescrita)
│   └── perfkit-analysis/              (MIT OR Apache-2.0, Frame Pacing 30/40/60/90/120 FPS + Comparador A/B com 5 vereditos e A/B vs B/A)
├── adapters/
│   ├── host/                          (MIT OR Apache-2.0, consumidor mínimo host sem GPU)
│   └── ps5-platform/                  (GPL-3.0-or-later, #![no_std], fronteira isolada Título vs Payload para PS5_PayloadSDK)
├── tools/
│   ├── perfkit-cli/                   (MIT OR Apache-2.0, CLI gerador de relatórios de Pacing e A/B sobre os 147 arquivos reais)
│   └── check_licenses.py              (MIT OR Apache-2.0, auditor automatizado de SPDX, Cargo.toml e grafo de licenças)
├── desktop/PerfKit.Studio/            (.NET 10 + Avalonia 11.3.24, MVVM, PerfKit.Studio.Contracts, xUnit Tests — zero estatística duplicada)
├── tests/ffi-c/                       (Consumidores reais C11 e C++20 compilados e executados com MSVC 14.52 + teste negativo sem `c-abi`)
├── fixtures/synthetic/                (Fixtures sintéticas rotuladas com `"synthetic": true`)
└── docs/                              (Inventário, arquitetura, investigações `orbitalstation.extreme` e alocador, relatórios reais e progresso.csv)
```

---

## 2. Branches encadeadas e commits

| Ordem | Etapa | Branch | Base | Commit | Escopo |
|---|---|---|---|---|---|
| 00 | Kit base | `main` | — | `4db7821` | Kit de planejamento original verificado (`38/38` SHA-256) |
| 01 | `BASE` | `feature/perf-inventario` | `main` | `70c3b82` | Inventário dos 3 repos, regressões de base e manifesto das 147 capturas reais |
| 02 | `CORE` | `feature/perf-monorepo` | `feature/perf-inventario` | `ffc36f1` | Workspace Rust `no_std`, licenciamento modular, C/C++ ABI e fundação `.NET 10` Avalonia |
| 02a | `CORE-CLOCK` | `feature/perf-clock` | `feature/perf-monorepo` | `5cd1b18` | Abstração de relógio (R34), `TickConverter`, calibrador, fallback conservador e microbenchmark |
| 03 | `DATA` | `feature/perf-contrato-dados` | `feature/perf-clock` | `88a0969` | Esquema `perfkit-session-1`, validação de limites/overflow/domínios e fixtures sintéticas |
| 04 | `IMPORT` | `feature/perf-importador-vulkan` | `feature/perf-contrato-dados` | `47e1b0a` | Importador `ps5vk-benchmark-2` reversível, SHA-256, paridade CSV e catálogo sem colisões |
| 08 | `PACE` | `feature/perf-frame-pacing` | `feature/perf-importador-vulkan` | `23688fd` | Frame Pacing Analyzer (30/40/60/90/120 FPS, cadência, caudas com guarda de amostra, stutters) |
| 11 | `AB` | `feature/perf-comparacao` | `feature/perf-frame-pacing` | *(HEAD desta branch)* | Comparador A/B (`IMPROVED`/`REGRESSED`/`STABLE`/`INCONCLUSIVE`/`INCOMPATIBLE`), `perfkit-cli`, estudos `orbitalstation.extreme` e alocador |

---

## 3. Matriz de licenciamento e auditoria automatizada

Auditada por `python tools/check_licenses.py`: **STATUS = PASS** (`22` arquivos-fonte SPDX verificados, `9` crates do workspace, `24` dependências externas permissivas, **0** dependências GPL em crates permissivas).

| Componente | Licença | Isolamento GPL |
|---|---|---|
| `perfkit-core`, `perfkit-clock`, `perfkit-protocol`, `perfkit-benchmark`, `perfkit-analysis`, `perfkit-ffi`, `perfkit-adapter-host`, `perfkit-cli`, `PerfKit.Studio` (.NET 10) | `MIT OR Apache-2.0` | Verificado automaticamente via `cargo metadata` (0 deps GPL/LGPL/AGPL) |
| `perfkit-adapter-ps5-platform` | `GPL-3.0-or-later` | Fronteira isolada para `PS5_PayloadSDK`; nenhum crate permissivo depende dele |
| Skills/personas próprias (etapa `13-AI`) | `MIT` | Política já codificada em `tools/check_licenses.py` |

Ver detalhes completos em [`docs/LICENSING.md`](../LICENSING.md) e [`THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md).

---

## 4. Resultados de testes e verificações

| Suíte / Verificação | Comando | Resultado |
|---|---|---|
| Formatação & Lint Rust | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (0 warnings) |
| Testes unitários & integração Rust | `cargo test --workspace` | **25/25 PASS** (inclui importação real de **147/147** arquivos `ps5vk-benchmark-2` e soak PS5 de 54.000 quadros) |
| Compile-time `mode-off` (zero avaliação) | `cargo test -p perfkit-core --no-default-features --features mode-off` + `clippy -D warnings` | **5/5 PASS** (0 side-effects em macros) |
| Cross-build PS5 `x86_64-unknown-freebsd` (`#![no_std]`) | `cargo check --release --target x86_64-unknown-freebsd -p perfkit-core -p perfkit-clock --no-default-features -p perfkit-adapter-ps5-platform` + `cargo build --release --target x86_64-unknown-freebsd -p perfkit-ffi --no-default-features --features c-abi,mode-light,panic-handler` | **PASS** (`libperfkit_ffi.a` gerado puro `no_std`) |
| Consumidores C11 e C++20 (MSVC 14.52) | `cl /std:c11` + `cl /std:c++20` contra `perfkit_ffi.lib` + teste negativo sem `c-abi` | **PASS** (C11 PASS, C++20 PASS, `perfkit_abi_version` ausente quando `c-abi` desativado) |
| Performance Studio `.NET 10` + Avalonia `11.3.24` | `dotnet test desktop/PerfKit.Studio/PerfKit.Studio.slnx -c Release` | **3/3 PASS** (`TreatWarningsAsErrors=true`, 0 alertas NuGet) |
| Auditoria de licenças & SPDX | `python tools/check_licenses.py` | **PASS** (`22` arquivos SPDX, 0 erros) |

---

## 5. Cobertura dos 147 datasets reais, Pacing e A/B

- **Importação (`04-IMPORT`)**: **147/147** arquivos reais de `C:\Dev\output` importados sem alterar entradas originais, com SHA-256, paridade linha-a-linha JSON/CSV, paridade de percentis nearest-rank e **0 sobrescritas** entre builds distintas do mesmo aparelho (`PS5 Fat` commits `0929a32f` e `f9a32cd0` preservados lado a lado).
- **Frame Pacing (`08-PACE`)**: ver [`docs/relatorios/frame-pacing-real-datasets.md`](frame-pacing-real-datasets.md). Destaque real descoberto pelo analisador:
  - `orbitalstation.balanced` (soak 15 min, 53.999 intervalos): `59,94 FPS`, `1% Low = 58,93`, `0,1% Low = 55,69`, `p50 = 16,682 ms`, `p99 = 16,737 ms`, `p99.9 = 17,789 ms`, `MAD = 0,0067 ms`, **0 stutters**.
  - `orbitalstation.extreme` (`120+600x3`, 1.800 intervalos, sem trava de 30 FPS): `37,58 FPS` médios mascarando **1.455 microstutters** (oscilação contínua entre 1 e 2 refreshes de 59,94 Hz).
- **Comparação A/B (`11-AB`)**: ver [`docs/relatorios/comparacao-ab-real-datasets.md`](comparacao-ab-real-datasets.md). Todos os pares existentes entre `PS5 Fat` e `PC llvmpipe` ou entre protocolos distintos (`120+600x3` vs `0+54000x1`/`0+10x50`) foram rigorosamente classificados como **`INCOMPATIBLE`**.

---

## 6. Diagnóstico de `orbitalstation.extreme` e hipóteses do alocador

- **`orbitalstation.extreme` (`over space`)**: ver [`docs/investigacoes/orbitalstation-extreme-over-space.md`](../investigacoes/orbitalstation-extreme-over-space.md). Os 4 passes (`sun`, `near`, `bounced`, `mirrored`) consomem **15,86 ms (~59,7% da GPU)** e exibem tempo quase invariante (~3,91–4,01 ms cada) apesar de `bounced` (`960x540`) ter 2,66x menos pixel-iterações que `sun` (`1920x1080`), apontando para combinação de **cache thrashing no G-buffer 4K em stride crescente**, **11 dispatches / 22 barreiras compute** e **84 B/px em 8 imagens intermediárias (incluindo `spaces[0]` não utilizado em `Path::Frames`)**.
- **Alocador**: ver [`docs/investigacoes/alocador-hipoteses.md`](../investigacoes/alocador-hipoteses.md). Priorizadas correções locais (`words: Vec<u32>` alocado 4x/quadro em `denoise.rs:220`, `Vec<Pass>` em `run.rs:680`, pré-reserva de capacidade) antes de qualquer mudança global em `Ps5Heap::realloc`.

---

## 7. Benchmark de overhead disponível no host (`clock_bench`)

Medido no host Windows (`cargo run --release -p perfkit-clock --example clock_bench`, ordem alternada 5 rodadas x 200 quadros):
- Latência de leitura `HostMonotonicClock`: **`p50 = 43 ns`**, `p95 = 52 ns`, `p99 = 57 ns`, `max = 395 ns`.
- `LightCollector`: **`dropped = 0`**, **0 alocações dinâmicas** no hot path, **0 gravações síncronas em disco**.
- Carga sintética de referência (`~98 µs/quadro`, 200 quadros): `off_p50 = 19,62 ms`, `light_p50 = 20,37 ms (+3,84%)`, `full_p50 = 18,95 ms (-3,40%)`. **Parecer honesto**: ruído de agendador Windows (±3–4%) supera o custo real por span (~86 ns) nessa janela curta -> meta `<1% LIGHT / <5% FULL` permanece **INCONCLUSIVE** até medição dedicada com janela mais longa/afinidade de núcleo no host e validação real no PS5.

---

## 8. Limitações e pendências de hardware

1. **Validação física no PS5 pendente** (`PS5 Fat`, `PS5 Slim`, `PS5 Pro`): todas as validações em hardware permanecem marcadas como `pendente` em `docs/progresso.csv`.
2. **Backend rápido de relógio PS5 (R34)**: `sceKernelReadTsc` / `sceKernelGetProcessTimeCounter` seguem atrás da política conservadora (`clock_gettime` fallback) até validação de frequência real, monotonicidade cross-core e migração de threads no console.
3. **Pares A/B reais compatíveis no console**: os datasets reais disponíveis em `C:\Dev\output` têm protocolos distintos entre commits; a validação A/B real em console requer duas builds executadas com o mesmo protocolo (ex.: `120+600x3`) em ordem alternada `A/B` e `B/A`.

---

## 9. Descrições de Pull Request (7 branches independentes — sem merge automático)

1. **`feature/perf-inventario` -> `main`**: `docs(base): inventário inicial do ecossistema, regressões de base e evidências preservadas (01-BASE)` — entrega [01-BASE-inventario.md](../inventario/01-BASE-inventario.md), manifesto SHA-256 dos 147 datasets reais e regressões de host.
2. **`feature/perf-monorepo` -> `feature/perf-inventario`**: `feat(core): monorepo Rust no_std, licenciamento modular, ABI C/C++ e fundação .NET 10 Avalonia (02-CORE)` — workspace, `perfkit-core` (`OFF`/`LIGHT`/`FULL`), `perfkit-ffi` (`c-abi` opcional verificado em C11/C++20 e `x86_64-unknown-freebsd`), adaptadores `host` e `ps5-platform` (GPL isolado), `PerfKit.Studio` (.NET 10) e `check_licenses.py`.
3. **`feature/perf-clock` -> `feature/perf-monorepo`**: `feat(clock): abstração de relógio de alta resolução, TickConverter e política conservadora PS5 (CORE-CLOCK)` — resposta arquitetural ao achado R34 com `perfkit-clock`, microbenchmark e [CORE-CLOCK-design.md](../arquitetura/CORE-CLOCK-design.md).
4. **`feature/perf-contrato-dados` -> `feature/perf-clock`**: `feat(data): contrato versionado perfkit-session-1, validação e fixtures sintéticas (03-DATA)` — `perfkit-protocol` com nulos explícitos, limites, overflow, domínios de relógio e fixtures rotuladas.
5. **`feature/perf-importador-vulkan` -> `feature/perf-contrato-dados`**: `feat(import): importador ps5vk-benchmark-2 reversível e catálogo sem colisões (04-IMPORT)` — `perfkit-benchmark` validado contra 147/147 arquivos reais sem sobrescrita.
6. **`feature/perf-frame-pacing` -> `feature/perf-importador-vulkan`**: `feat(pace): analisador de Frame Pacing com orçamentos 30–120 FPS e guarda de caudas (08-PACE)` — `perfkit-analysis::pacing` validado em séries sintéticas e soak PS5 de 54k quadros.
7. **`feature/perf-comparacao` -> `feature/perf-frame-pacing`**: `feat(ab): comparador A/B, perfkit-cli e investigações extreme/alocador (11-AB)` — `perfkit-analysis::ab`, `perfkit-cli`, relatórios reais e estudos documentais.

---

## 10. Próximas etapas recomendadas (após revisão do Marco 1)

1. **`05-TRACE` (`feature/perf-runtime`)**: runtime `no_std` de tracing lock-free por thread sobre `perfkit-core` + `perfkit-clock`.
2. **`06-CPU` (`feature/perf-cpu-profiler`)** e **`07-GPU` (`feature/perf-gpu-profiler`)**: profilers de CPU e GPU integrando `ps5-vulkan::Timestamps`/`Counters` atrás de `adapters/ps5-vulkan` (`GPL-3.0-or-later`).
3. **`09-MEM`**, **`10-FREEZE`**, **`12-TOOLS`**, **`13-AI`**, **`14-PILOT`**: fechar o MVP integrado antes de evoluir `PerfKit.Studio` na etapa **`22-DESK`** e o servidor MCP host em **`23-MCP`**.
