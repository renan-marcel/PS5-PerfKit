# 01 · BASE — Inventário do Ecossistema PS5-PerfKit

- **Etapa**: `01-BASE` (`inventario`)
- **Branch**: `feature/perf-inventario`
- **Perspectiva**: `ps5-architect` (Principal Performance Architect) · Skill: `ps5-performance-audit`
- **Data da coleta**: 2026-12-26 (host Windows 11 Build 26100, sem acesso direto a hardware PS5 nesta sessão; evidências reais de PS5 Fat FW 13.60 existentes em disco foram validadas no host)

---

## 1. Verificação de existência do PS5-PerfKit e ecossistema local

- **PS5-PerfKit**: **não existia como repositório implementado**. `C:\Dev\ps5_perfkit` continha apenas o kit de planejamento em `docs/` (38 arquivos validados com `SHA256SUMS.txt`: `38/38 OK`, 0 divergências). Nenhum dos três repositórios de referência (`PS5_PayloadSDK`, `PS5_Vulkan`, `PS5_VulkanTemplate`) ou `ps5-perf-mcp` referencia `PS5-PerfKit`.
- **Inicialização local**: repositório Git local inicializado em `C:\Dev\ps5_perfkit` com commit base imutável em `main` (`4db7821`) contendo o kit original e branch isolada `feature/perf-inventario` para esta etapa. O monorepo Rust/.NET será criado na etapa `02-CORE`.
- **Projeto adjacente relevante encontrado**: `C:\Dev\ps5-perf-mcp` (`main`, SHA `3b07b99ec99715b087dbe72ccd7287704eec2765`, daemon Rust `#![no_std]` `ps5-perfd.elf` com MCP Streamable HTTP direto no console para RAM direta/flexível, temperatura CPU/SoC, RSS por processo e diff de baseline). Não substitui o `PS5-PerfKit` (que cobre tracing de frame/CPU/GPU, importação `ps5vk-benchmark-2`, CLI, Performance Studio .NET 10, MCP host e gates CI), mas é referência útil para transporte/telemetria viva na etapa `21-LIVE`/`23-MCP`.

---

## 2. Mapa dos três repositórios de referência

| Repositório | Caminho local | Branch / SHA efetivo | Remotes | Trabalho local preservado | Licença | Proprietário / Escopo |
|---|---|---|---|---|---|---|
| **PS5_PayloadSDK** | `C:\Dev\PS5_PayloadSDK` | `main` · `30617ca3d93fc132acaa87ab093b3603c09b4c32` (v1.7.2) | `origin`: `renan-marcel/PS5_PayloadSDK`, `upstream`: `mihawk-99/PS5_PayloadSDK` | `?? Docs/Prompt-Investigacao-Memoria-Direta.md` (intocado) | **GPL-3.0-or-later** (C SDK + `platform/` + `rust/`); headers `libc++` upstream Apache-2.0 WITH LLVM-exception; `regex` musl MIT | Camada de plataforma (`libps5platform.a`, `ps5-sys`, `ps5-platform`: heap em memória direta, memória direta/flexível, tempo, threads, canais, fs, klog, suíte de 195 etapas) |
| **PS5_Vulkan** | `C:\Dev\PS5_Vulkan` | `feature/atualizacao-as` · `675639157d5baffec6535c0076365dad257dd6f0` | `origin`: `mihawk-99/PS5_Vulkan`, `renan`: `renan-marcel/PS5_Vulkan` | `?? docs/PS5-Vulkan-Kit-Unificado/` (intocado) | **GPL-3.0-or-later** (`ps5-vulkan`, bridge, tooling); RADV/Mesa **MIT**; `ash` **MIT/Apache-2.0**; `opengnm-psbc` **MIT**; `libc++`/`libunwind` **Apache-2.0 WITH LLVM-exception** | Driver RADV/port, receita de link (`radv-link.sh`), primitivas GPU seguras `#![no_std]` (`ps5-vulkan`: `Frame` typestate, `Timestamps`, `Counters`, `Device::memory`, `PipelineCache`, `mock-driver`) e achados de hardware (`HARDWARE_FINDINGS.md`) |
| **PS5_VulkanTemplate** | `C:\Dev\PS5_VulkanTemplate` | `release/1.5.0` · `d8ea5583c45d2cb579606ac5bef56ce9ad187c2f` (Rust Samples v1.5.0 / PPSA99230) | `origin`: `renan-marcel/PS5_VulkanTemplate`, `upstream`: `mihawk-99/PS5_VulkanTemplate` (push desabilitado) | Árvore limpa | Raiz/samples C++ **MIT**; `rust/` e título Rust (`PPSA99230`) **GPL-3.0-or-later**; `crates/kit` **GPL-3.0-or-later**; `glam`/`serde`/`serde_json` **MIT/Apache-2.0**; `zune-png` **MIT/Apache-2.0/Zlib** | Integração gráfica consumidora, 55 amostras + 67 cenários de benchmark (`ps5vk-benchmark-2`), `Meter`, `Watch`, `Pace`, `Arena`, `Crew`, `tools/bench.py` e `tools/report.py` |

### 2.1 Dependências fixadas e desvios observados

| Consumidor | Dependência | Revisão / Versão fixada | Observação |
|---|---|---|---|
| `PS5_Vulkan/tools/setup-native-dependencies.sh` | `PS5_PayloadSDK` | `6283b8bdb73b3c3ba10a923955ea14b83b93235e` (v1.7.1) | Checkout local de `PS5_PayloadSDK` está em `30617ca3` (v1.7.2, FW 14.23–14.42); **desvio de pin** a respeitar (nunca quebrar consumidores com atualização implícita) |
| `PS5_Vulkan/tools/setup-native-dependencies.sh` | `zlib` | `1.3.2` (SHA-256 verificado) | Estático em `.deps/native/zlib` |
| `PS5_Vulkan/tools/rust-test.sh` | `PS5_Mesa` | `1ba9874f478657ccf6da72ce55f0260164cc0bd0` | RADV sem asserções em release |
| `PS5_Vulkan/rust/vulkan/Cargo.toml` | `ash` | `=0.38.0` (`default-features = false`) | Edition `2024`, toolchain `1.91.1`, `panic = "abort"` |
| `PS5_VulkanTemplate/rust/Cargo.toml` | `ps5-vulkan`, `mock-driver` | `rev = "675639157d5baffec6535c0076365dad257dd6f0"` | **Exatamente igual** ao `HEAD` local de `PS5_Vulkan` |
| `PS5_VulkanTemplate/rust/tools/build-title.sh` | `PS5_Vulkan` (partida/link) / `PS5_Mesa` / `PS5_PayloadSDK` | `cb669a2b` / `1ba9874f` / `6283b8bd` | Toolchain Rust `1.91.1`, edition `2024`, target `x86_64-unknown-freebsd` |

### 2.2 CI existente nos três repositórios

- **PS5_PayloadSDK**: `.github/workflows/rust.yml` (Docker `./docker/rust-test/test.ps1` + `python3 -B rust/suite/test_reports.py` + validação de `SHA256SUMS`, 25 ELFs e 3 `.so`), `ubuntu-latest.yml`, `macos-latest.yml`, `pages.yml`.
- **PS5_Vulkan**: `.github/workflows/rust-ci.yml` (`host-checks`, `cross-build`, `vulkan-layer`, `docs`, `native-unaffected` usando `tools/rust-test.sh` e `tools/rust-vulkan.sh`), `tooling.yml`, `pages.yml`.
- **PS5_VulkanTemplate**: `.github/workflows/rust.yml` (matriz `lint`, `test`, `host` com `llvmpipe` + `VK_LAYER_KHRONOS_validation` + `VK_KHRONOS_VALIDATION_VALIDATE_SYNC=true`, `release` para `x86_64-unknown-freebsd` via `rust/tools/check.sh`), `build.yml`, `rust-release.yml`, `pages.yml`.

### 2.3 Ferramentas instaladas no host atual (Windows 11)

| Ferramenta | Status | Versão / Caminho verificado |
|---|---|---|
| `git` | Disponível | `2.56.1.windows.2` (`C:\Program Files\Git\cmd\git.exe`) |
| `rustc` / `cargo` / `rustup` | Disponível (fora do PATH padrão; em `%USERPROFILE%\.cargo\bin`) | `1.99.1 (58cf8f9c3 2026-10-13)` + `nightly-x86_64-pc-windows-msvc`; targets instalados: `x86_64-pc-windows-msvc`, `x86_64-pc-windows-gnullvm` (**sem `x86_64-unknown-freebsd`** e sem toolchain `1.91.1`) |
| `.NET SDK` | Disponível | `10.0.405` (`C:\Program Files\dotnet\dotnet.exe`, runtimes `8.0.29`, `10.0.9`, `10.0.16`, `Microsoft.WindowsDesktop.App 10.0.16`) |
| `python` | Disponível | Python `3.13` (`C:\Users\Renan\AppData\Local\Programs\Python\Python313\python.exe`; atenção: `py.exe` aponta para `C:\Python34\python.exe` legado) |
| Visual Studio / MSVC | Disponível (requer `vcvars64.bat` para PATH) | Visual Studio 18 Enterprise (`MSVC 14.52.37025`) |
| `docker` | Disponível e ativo | Server `29.10.2` (`C:\Program Files\Docker\Docker\resources\bin\docker.exe`) |
| `gh` | Disponível | `C:\Program Files\GitHub CLI\gh.exe` |
| `clang` / `cmake` / `ninja` / `wsl` | Ausentes no host nativo | Não encontrados no PATH (WSL não instalado; builds Linux/FreeBSD PS5 usam Docker) |

### 2.4 Compatibilidade de licenças

- `PS5_PayloadSDK`, `PS5_Vulkan` (`ps5-vulkan`) e `PS5_VulkanTemplate/rust` são **GPL-3.0-or-later**.
- Qualquer módulo do `PS5-PerfKit` que linkar diretamente `libps5platform.a` ou `ps5-vulkan` em um binário final fica sujeito à compatibilidade com **GPL-3.0-or-later**.
- Para o núcleo `PS5-PerfKit` (`no_std` core + contrato de dados + ferramentas host/Studio), recomenda-se licença compatível com GPL-3.0-or-later (ex.: **MIT OR Apache-2.0** para crates independentes de contrato/runtime puro, ou **GPL-3.0-or-later** para todo o monorepo — a confirmar formalmente em `02-CORE`, mantendo isolamento estrito de dependências GPL nos adaptadores).

---

## 3. Localização exata dos recursos-chave solicitados

| Recurso | Localização exata | Papel atual e observações técnicas |
|---|---|---|
| **`meter.name`** | `C:\Dev\PS5_VulkanTemplate\rust\crates\app\src\run.rs:680` (definição em `crates\app\src\metrics\mod.rs:197-204`) | Registra os nomes/extensões de passes da série atual (`Vec<Pass>`). Se o conjunto muda, limpa `series`, zera `count` e `open`. **Achado**: em `run.rs:680`, aloca `Vec<Pass>` a cada quadro (`sample.passes().into_iter().chain([screen]).collect()`) apenas para comparar `self.passes != passes`. |
| **`watch`** | `C:\Dev\PS5_VulkanTemplate\rust\crates\app\src\watch.rs` (`Step`, `Event`, `Journal` lock-free de 128 slots atômicos, `Incident`, `Judge`, `Watch`, `STORIES` sintéticos; usado em `run.rs` e `samples\freezediagnostic.rs`). Também `watch()` em `C:\Dev\PS5_PayloadSDK\rust\suite\read_suite.py:165` (monitor HTTP/FTP do PS5Launcher). | Já implementa detecção de travamento sem locks no hot path (SPSC/SPMC por contador de versão), diferenciando `Load` (paciência 15x), `Fence` (GPU sem estágio conhecido), `Acquire`/`Present` (display) e `Work`/`Record` (CPU). |
| **`heap`** | `C:\Dev\PS5_PayloadSDK\rust\ps5-platform\src\heap.rs` (wrapper `GlobalAlloc` `Ps5Heap`, `stats()`, `trim()`, `try_buffer()`) e `C:\Dev\PS5_PayloadSDK\platform\src\heap.c` (8 arenas `dlmalloc` `mspace` em memória direta com `HEAP_GAP = 2 MiB` entre segmentos, `ps5_heap_realloc`, `ps5_heap_stats`, `ps5_heap_trim`). No Template: `crates\ps5\src\memory.rs` (`posix_memalign`/`free`). | **Achado**: `Ps5Heap` em `heap.rs` implementa apenas `alloc` (`ps5_heap_memalign`) e `dealloc` (`ps5_heap_free`), delegando `realloc` ao fallback padrão do Rust (alloc + copy + free), apesar de `ps5_heap_realloc` existir em `heap.c` (ressalva de alinhamento > 16 bytes: requer benchmark antes de alterar, conforme `00-LEIA-ME.md`). |
| **`channel`** | `C:\Dev\PS5_PayloadSDK\rust\ps5-platform\src\channel.rs` (`Channel<const N: usize>`, FIFO limitado de `usize` sem heap, gate atômico `AtomicBool`, `send_timeout`/`recv_timeout` via `thread::wait_until`); benchmark Linux em `rust\ps5-platform\tests\performance.rs`. | Primitiva reutilizável em `no_std` para sinalização/filas leves; para ring-buffers de eventos de alta taxa, um SPSC por produtor evita contenção no `gate` único. |
| **`bench.py`** | `C:\Dev\PS5_VulkanTemplate\rust\tools\bench.py` (100 linhas, Python 3 stdlib) | Validador de integridade `ps5vk-benchmark-2`: confere paridade exata entre `.json` e `.csv`, sequência de quadros `0..(warmup+frames)`, recalcula percentis nearest-rank (`p50`, `p95`, `p99`, `max`) e verifica `complete == (len(series) == repeats)`. |
| **`report.py`** | `C:\Dev\PS5_VulkanTemplate\rust\tools\report.py` (196 linhas, Python 3 stdlib) | Consolida diretórios de benchmark em Markdown comparando `PS5 Fat`, `PS5 Slim`, `PS5 Pro` e GPUs PC, detecta crescimento de memória entre criações (`leaks()`) e tempo acumulado de path tracing (`until_done()`). **Limitação crítica**: "Several folders may be of one console: the last one wins" — sobrescreve colisões da mesma máquina, justificando a etapa `04-IMPORT`. |
| **R33–R38 / R68 (custo de instrumentação)** | `C:\Dev\PS5_Vulkan\docs\HARDWARE_FINDINGS.md:3259-3318` | **R34 (probe de 10.000 chamadas no console)**: `clock_gettime` = **20,3 µs**, `getpid` = 20,1 µs, `sceKernelReadTsc` = **11,8 ns**, `sceKernelGetProcessTimeCounter` = **12,1 ns**, mutex sem contenção = 16,3 ns, TSC = `1.596.300.232 Hz`. **Achado**: `PS5_VulkanTemplate/rust/crates/ps5/src/console.rs:197` chama `clock_gettime(CLOCK_MONOTONIC)` em `now()`, chamado ~10+ vezes por quadro (`Meter` + `Watch`) -> ~200 µs/quadro potenciais de syscall pura no PS5. |
| **Primitivas GPU / Memória / Pacing** | `PS5_Vulkan/rust/vulkan/ps5-vulkan/src/{pipeline.rs,device.rs,cache.rs,frame.rs}`; `PS5_VulkanTemplate/rust/crates/app/src/{pace.rs,arena.rs,crew.rs,bench.rs}`; `PS5_PayloadSDK/rust/ps5-platform/src/{diagnostics.rs,time.rs,sync.rs,thread.rs}` | `Timestamps` (até 32 pontos/quadro), `Counters` (pipeline stats), `Device::memory()`, `PipelineCache`, `Pace`/`Rhythm`/`histogram`, `Arena`/`Space`, `Band`/`Crew`, `diagnostics::memory_info()` (diferencia título vs payload). |

---

## 4. Matriz de execução: PC vs PS5 Payload vs PS5 Título

| Dimensão | PC (Host Windows/Linux) | PS5 Payload (`.elf` via elfldr/PS5Launcher) | PS5 Título (`eboot.bin` / `PPSAxxxxx`) |
|---|---|---|---|
| **Target / Runtime** | `x86_64-pc-windows-msvc` / `x86_64-unknown-linux-gnu` (`std`) | `x86_64-unknown-freebsd` (`#![no_std]`, sem `std`, `panic = "abort"`) | `x86_64-unknown-freebsd` (`#![no_std]`, sem `std`, `panic = "abort"`) |
| **Relógio de alta resolução** | `std::time::Instant` (`QueryPerformanceCounter` / `clock_gettime`) | `clock_gettime(CLOCK_MONOTONIC)` (~20,3 µs/chamada no PS5) ou `sceKernelReadTsc` / `sceKernelGetProcessTimeCounter` (~12 ns — requer calibração explícita de frequência) | Mesmo que payload; hoje `console.rs:197` usa `clock_gettime` (~20,3 µs). `PerfKit` deve separar domínio de relógio (`tsc` vs `monotonic` vs `gpu_timestamp`) |
| **Memória direta** | Não aplicável (`unavailable`) | `diagnostics::memory_info().direct.total == None` (pool limitado ~54–96 MiB livres em 2 faixas; `ForApp` recusado; evidência `probe-2026-12-23-payload`) | `direct.total == Some(~12 GiB)` (`12.884.901.888 B` medidos em FW 13.60); heap multi-arena `libps5platform.a` (`HEAP_ARENAS=8`, `HEAP_GAP=2 MiB`) |
| **Memória flexível** | Não aplicável (`unavailable`) | Disponível (`sceKernelConfigured/AvailableFlexibleMemorySize`, ex.: 448 MiB config / 403 MiB disp.) | Disponível (separada da memória direta; reportar ambos os pools independentemente) |
| **GPU / Vulkan (RADV)** | Vulkan loader nativo ou `llvmpipe` + `VK_LAYER_KHRONOS_validation` + `mock-driver` | **Não aplicável por padrão** (payload não linka RADV nem substitui título) | RADV (`PS5_Mesa`) linkado estaticamente via `PS5_Vulkan/tools/radv-link.sh`; `Timestamps` (<=32 pontos) e `Counters` via `ps5-vulkan`; sem validation layers no console |
| **Threads / Stack** | `std::thread` | `pthread_create` (stack padrão 64 KiB; pedir explicitamente >=1–2 MiB para workers) | `pthread_create` com `STACK = 1 MiB` (`crates/ps5/src/threads.rs`); `Band`/`Crew` + thread `patrol` |
| **I/O e Arquivos** | Filesystem local (`std::fs`) | `/user/temp/...` (evidência `write()` 26–231 MiB/s vs `fwrite()` 3–13 MiB/s em `probe-2026-09-26-files`) | `/app0/...` (arquivos do título, `benchmarks/*.json|csv`, `test-results.txt`); **nunca escrever durante quadros medidos** |
| **Encerramento** | Retorno normal do `main` | Retorno normal do payload | **Nunca `exit()` ou retorno de `_start`**: encerrar via `sceSystemServiceLoadExec("exit", NULL)` |
| **Sem extensão / contador** | Marcar `null` / `unavailable` (nunca `0`) | Marcar `unsupported` / `unavailable` (ex.: `direct.total = None`) | Marcar `null` / `unavailable` (ex.: `gpu_ns = None` sem `timestamp_bits`, `descriptor_heap` indisponível) |

---

## 5. Mapa Reutilizar · Extrair · Criar (visão de arquitetura para as 29 etapas)

| Decisão | Componente / Origem | Etapas impactadas | Racional arquitetural |
|---|---|---|---|
| **REUTILIZAR** | `PS5_PayloadSDK`: `libps5platform.a`, `ps5-sys`, `ps5-platform` (`diagnostics::memory_info`, `heap::stats/trim`, `time`, `sync`, `thread`, `channel`) | `02-CORE`, `05-TRACE`, `09-MEM`, `15-THREAD`, `19-ALLOC` | Preserva camada de plataforma no SDK; sem copiar código ou headers do SDK |
| **REUTILIZAR** | `PS5_Vulkan`: `ps5-vulkan` (`Timestamps`, `Counters`, `Device::memory`, `PipelineCache`, `Frame` typestate) e `mock-driver` | `02-CORE`, `07-GPU`, `17-PSO`, `14-PILOT` | Preserva primitivas GPU no wrapper; `mock-driver` viabiliza testes de falha determinísticos no host |
| **REUTILIZAR** | `PS5_VulkanTemplate`: esquema `ps5vk-benchmark-2`, `tools/bench.py` (validação de referência), `tools/compare.py`, critérios de imagem/sync | `04-IMPORT`, `08-PACE`, `11-AB`, `14-PILOT`, `25-CI` | Garante compatibilidade retroativa com 100% das capturas reais já produzidas |
| **EXTRAIR / ADAPTAR** | `PS5_VulkanTemplate`: `watch.rs` (`Journal` lock-free, `Judge`, `Incident`, `STORIES`) | `05-TRACE`, `10-FREEZE` | Generalizar para runtime/analisador de freeze no `PS5-PerfKit`, mantendo compatibilidade com `PS5_VulkanTemplate` |
| **EXTRAIR / ADAPTAR** | `PS5_VulkanTemplate`: `metrics/mod.rs` (`Summary` nearest-rank, `Meter` multi-pass) e `pace.rs` (`Pace`, `Rhythm`, `Beat`, `histogram`, `cadence`) | `07-GPU`, `08-PACE`, `14-PILOT` | Unificar estatísticas de frame pacing e séries sem duplicar fórmulas de percentil |
| **EXTRAIR / ADAPTAR** | `PS5_VulkanTemplate`: `arena.rs` (`Space`/`Arena` GPU suballocator) e `crew.rs` (`Band`/`Crew`) | `19-ALLOC`, `20-JOBS` | Base comprovada em `no_std` para experimentação controlada de alocadores e job system |
| **CRIAR (PS5-PerfKit)** | Monorepo `PS5-PerfKit`: `perfkit-core` (`#![no_std]`, zero-cost disabled path, C ABI opcional), `perfkit-schema` (contrato versionado em ns/bytes/domínio de relógio), `perfkit-import` (importador `ps5vk-benchmark-2` sem colisões), `perfkit-analysis` (CPU/GPU/PACE/MEM/FREEZE/AB/THREAD/IO/PSO/TEX), `perfkit-cli`, `perfkit-live`, `perfkit-mcp`, `PerfKit.Studio` (.NET 10) | `02-CORE` a `29-REL` | Nova camada de observabilidade, comparação estatística A/B, UI desktop .NET 10, MCP host, advisor e regression gate |

---

## 6. Regressões executadas e evidências reais preservadas

### 6.1 Regressões executadas no host (2026-12-26)

| Repositório / Alvo | Comando reproduzível | Resultado | Observações |
|---|---|---|---|
| **Kit PS5-PerfKit** | Verificação SHA-256 de `docs/SHA256SUMS.txt` | **PASS** (`38/38` arquivos, 0 divergências) | Integridade do kit confirmada antes do commit inicial |
| **PS5_PayloadSDK** (`30617ca3`) | `python -B rust/suite/test_reports.py artifacts/rust/295825d8-8cc3-46ed-ad4a-6001a8d187b0/reports` | **PASS** (`6/6` testes OK, 0.143s) | Valida relatórios da suíte de 195 etapas e simulação do `watch()` |
| **PS5_PayloadSDK** (evidências HW) | `python -B platform/evidence/*/check.py` (6 scripts) | **PASS** (`6/6` PASS) | Confirma evidências reais de memória direta/flexível, mmap 12 GiB, `write()` 231 MiB/s vs `fwrite()` 13 MiB/s, stacks de thread e limites de payload |
| **PS5_Vulkan** (`67563915`, Python) | `python -m unittest discover -s tests -p "test_rust*.py"` | **PASS** (`18/18` testes OK, 64 cases + 3000 frames) | Ferramental Rust/bridge verificado no host |
| **PS5_Vulkan** (`67563915`, Rust) | `cargo +1.99.1 test --workspace --locked --offline` em `rust/vulkan` | **PASS** (`65/65`: 20 `present` + 5 unit + 17 `lifetimes` + 17 `resources` + 6 doctests) | `ps5-vulkan` + `mock-driver` compilam e passam 100% no Windows host (`target/` temporário removido após teste) |
| **PS5_VulkanTemplate** (`d8ea5583`, Rust) | `cargo +1.99.1 test --workspace --exclude samples-ps5 --exclude host` (via `--config` apontando patch local para `PS5_Vulkan@67563915`; `Cargo.lock` restaurado após execução) | **PASS** (`143/143`: 120 `app` incl. `every_call_can_fail`, `watch`, `pace`, `bench`, `arena`, `metrics` + 4 `components` + 10 `kit` + 9 `sound`) | Nenhuma modificação deixada no checkout do Template |
| **Datasets reais `ps5vk-benchmark-2`** | `python C:\Dev\PS5_VulkanTemplate\rust\tools\bench.py <todos os 147 JSONs>` | **PASS** (`147/147` arquivos em 6 diretórios, exit 0) | Paridade JSON/CSV e percentis nearest-rank 100% confirmados |
| **Relatório comparativo real** | `python C:\Dev\PS5_VulkanTemplate\rust\tools\report.py fat=C:\Dev\output\scen\ps5 C:\Dev\output\scen\short\benchmarks` | **PASS** (exit 0, 359 linhas salvas em `docs/inventario/evidencias/report-real-ps5-vs-pc.md`) | Evidência preservada sem alterar entradas originais |

### 6.2 Conjunto de resultados reais preservados

O manifesto completo com hashes SHA-256 está em [`docs/inventario/evidencias/datasets-manifest.json`](evidencias/datasets-manifest.json) e o relatório gerado em [`docs/inventario/evidencias/report-real-ps5-vs-pc.md`](evidencias/report-real-ps5-vs-pc.md). Resumo dos 6 conjuntos preservados em `C:\Dev\output`:

| Dataset | Sistema / GPU | Tela | Protocolo | Commit amostras / camada | Arquivos | Destaques reais observados |
|---|---|---|---|---|---|---|
| `C:\Dev\output\scen\ps5` | PS5 Fat (`RADV NAVI21`, Vulkan 1.4.354, driver `0x6802000`) | 3840x2160 | `120+600x3` (e `0+64x3`) | `0929a32f` / `67563915` | 67 JSON + 67 CSV | `computecloth` GPU p50 `0.923 ms`, `descriptorbenchmark.each` CPU p99 `3.955 ms` vs p50 `0.394 ms`, `memorystress` `own_create_ns=9502` vs `shared_create_ns=2820` |
| `C:\Dev\output\scen\ps5-15min` | PS5 Fat FW `13.60` (`RADV NAVI21`) | 3840x2160 | `0+54000x1` | `f9a32cd0` / `67563915` | 1 JSON + 1 CSV | `orbitalstation.balanced`: frame p50 `16.682 ms`, p99 `16.737 ms`, max `18.176 ms`; CPU p50 `0.200 ms`, GPU p50 `5.875 ms` / max `6.297 ms` |
| `C:\Dev\output\scen\ps5-reopen` | PS5 Fat FW `13.60` (`RADV NAVI21`) | 3840x2160 | `0+10x50` | `f9a32cd0` / `67563915` | 1 JSON + 1 CSV | `orbitalstation.extreme`: GPU p50 `25.781 ms` / p99 `26.506 ms`; 4 passes `over space` consomem ~15,5 ms (~60% da GPU); memória estável após 50 reaberturas |
| `C:\Dev\output\scen\short\benchmarks` | PC `llvmpipe (LLVM 19.1.7)` | 1920x1080 | `2+6x3` (e `0+64x3`) | `733db8c4` / `67563915` | 67 JSON + 67 CSV | Baseline funcional de software no PC (não comparável a PS5 em desempenho) |
| `C:\Dev\output\scen\reopen\benchmarks` | PC `llvmpipe (LLVM 19.1.7)` | 1920x1080 | `0+1x50` | `733db8c4` / `67563915` | 10 JSON + 10 CSV | Teste de reabertura/memória em PC |
| `C:\Dev\output\bg\tpl-host\benchmarks` | PC `llvmpipe (LLVM 19.1.7)` | 1920x1080 | `3+12x2` | `fd7a4b1e` / `67563915` | 1 JSON + 1 CSV | `shadowmapping` em commit distinto (`fd7a4b1e` vs `733db8c4`) — útil para testes negativos/A-B de protocolo diferente em `04-IMPORT`/`11-AB` |

---

## 7. Mapa inicial de gargalos e três hipóteses priorizadas (`ps5-architect`)

> Nota metodológica: itens abaixo separam **observação verificada** de **hipótese a validar**; nenhuma alteração de otimização deve ser aprovada sem experimento A/B comparável no mesmo console.

| Prioridade | Hipótese | Evidência atual (fonte e localização) | Custo / Risco | Responsável | Menor medição discriminante e sinal de refutação |
|---|---|---|---|---|---|
| **1** | **Overhead de relógio via syscall (`clock_gettime`) no hot path de instrumentação no PS5**: `console.rs:197` chama `clock_gettime(CLOCK_MONOTONIC)` em cada `now()` (`Meter` + `Watch.step` ~10+ vezes/quadro), podendo custar ~200 µs/quadro de CPU no PS5. | R34 (`PS5_Vulkan/docs/HARDWARE_FINDINGS.md:3261`): `clock_gettime` = 20,3 µs vs `sceKernelReadTsc` = 11,8 ns (~1.700x). `PS5_VulkanTemplate/rust/crates/ps5/src/console.rs:197`. | Baixo custo de código / Risco médio (calibração de frequência TSC e monotonicidade entre núcleos). | `ps5-cpu` (`05-TRACE` / `06-CPU`) | Microbenchmark A/B no PS5 alternando `clock_gettime` vs `sceKernelGetProcessTimeCounter`/`sceKernelReadTsc` com 100 spans/quadro. **Refutação**: se o delta de CPU exclusivo p50/p99 for < 20 µs/quadro ou se houver drift/inversão entre threads. |
| **2** | **Passes de filtragem espacial (`* over space`) dominam o orçamento GPU em `orbitalstation.extreme` (~60% da GPU)**: 4 passes (`sun/near/bounced/mirrored, over space`) somam ~15,5 ms de 25,8 ms p50 GPU em 4K. | Real PS5 Fat FW 13.60 (`C:\Dev\output\scen\ps5-reopen\orbitalstation.extreme.json`, validado por `bench.py`): cada pass `over space` leva `3,79–3,91 ms` p50 (`4,11–4,28 ms` p99). | Médio custo de implementação / Risco médio (fidelidade visual e estabilidade temporal). | `ps5-render` + `ps5-gpu` (`07-GPU` / `14-PILOT`) | Medir ganho por pass alterando apenas escala/raio/separação de um filtro por vez com imagem de controle (`compare.py` <= limite). **Refutação**: degradação visual acima do limite ou redução GPU < 10% do pass. |
| **3** | **Realocação do `Ps5Heap` (`GlobalAlloc::realloc` default alloc+copy) e alocação por quadro em `meter.name`**: `heap.rs` não expõe `ps5_heap_realloc` e `run.rs:680` aloca `Vec<Pass>` por quadro. | `PS5_PayloadSDK/rust/ps5-platform/src/heap.rs:51-60` vs `platform/src/heap.c:331`; `PS5_VulkanTemplate/rust/crates/app/src/run.rs:680`. | Baixo custo / Risco médio (over-alignment > 16 B em `mspace_realloc` exige guarda). | `ps5-memory` (`09-MEM` / `19-ALLOC`) | Benchmark de crescimento de `Vec`/cargas reais medindo alocações/quadro, tempo de realocação e fragmentação (`HeapStats`). **Refutação**: se realocações representarem < 1% do tempo CPU ou aumentarem `mapped_bytes`/fragmentação. |

---

## 8. Lacunas e bloqueios catalogados

1. **Hardware PS5 indisponível nesta sessão**: nenhuma execução ao vivo em PS5 Fat/Slim/Pro foi realizada; apenas evidências reais já coletadas em PS5 Fat FW 13.60 foram revalidadas no host. `PS5 Slim` e `PS5 Pro` seguem sem medições reais em qualquer repositório.
2. **Cross-compilação FreeBSD (`x86_64-unknown-freebsd`) e C/C++ nativo no Windows**: o host Windows tem `rustc 1.99.1` (alvos Windows), MSVC 14.52 e Docker `29.10.2`, mas não possui `x86_64-unknown-freebsd` instalado no `rustup`, nem `clang`/`llvm-readelf`/`llvm-nm` nativos no PATH. Cross-builds PS5 e testes Linux de `PS5_PayloadSDK` exigem instalar o target `x86_64-unknown-freebsd` e/ou usar container Docker.
3. **Validação Vulkan host no Windows**: `PS5_VulkanTemplate/rust/crates/host` requer loader Vulkan + driver/validation layers instalados no host (no CI oficial roda em `ubuntu-24.04` com `llvmpipe`).
4. **Colisões no `report.py` e ausência de `console` em `scen/ps5`**: os 67 arquivos de `C:\Dev\output\scen\ps5` têm `"console": null` (exigindo prefixo manual `fat=`), e `report.py` sobrescreve execuções diferentes do mesmo dispositivo — lacuna direta a ser resolvida em `03-DATA` e `04-IMPORT`.
5. **Desvio de pin do `PS5_PayloadSDK`**: `PS5_Vulkan` e `PS5_VulkanTemplate` fixam `6283b8bd` (v1.7.1), enquanto o checkout local `PS5_PayloadSDK` está em `30617ca3` (v1.7.2).

---

## 9. Riscos, rollback e descrição de PR (`feature/perf-inventario`)

- **Riscos**: nenhuns para os repositórios existentes (`PS5_PayloadSDK`, `PS5_Vulkan`, `PS5_VulkanTemplate` permaneceram 100% inalterados). Risco baixo de desatualização do inventário caso os checkouts irmãos avancem antes de `02-CORE` (mitigado pelo registro explícito de todos os SHAs).
- **Rollback**: basta descartar ou reverter a branch `feature/perf-inventario` em `C:\Dev\ps5_perfkit` (`git checkout main && git branch -D feature/perf-inventario`), preservando intacto o commit base `main` (`4db7821`).
- **Descrição de PR sugerida** (repositório `PS5-PerfKit`, branch `feature/perf-inventario` -> `main`):
  - **Título**: `docs(base): inventário inicial do ecossistema, regressões de linha de base e evidências preservadas (01-BASE)`
  - **Resumo**: entrega o inventário completo de `PS5_PayloadSDK` (`30617ca3`), `PS5_Vulkan` (`67563915`) e `PS5_VulkanTemplate` (`d8ea5583`), localização verificada de `meter.name`, `watch`, `heap`, `channel`, `bench.py`, `report.py` e achados R34/R37/R68, matriz PC/Payload/Título, mapa Reutilizar/Extrair/Criar para as 29 etapas, execução das regressões de host disponíveis (`6/6` PayloadSDK reports, `6/6` evidence checks, `18/18` Vulkan Python, `65/65` `ps5-vulkan` Rust, `143/143` Template Rust, `147/147` arquivos reais `ps5vk-benchmark-2`), manifesto SHA-256 das evidências preservadas e atualização do `docs/progresso.csv`.
  - **Próxima etapa**: `02-CORE` (`feature/perf-monorepo`) — criação do workspace Rust `no_std` + ABI C/C++ + estrutura `.NET 10` do Performance Studio.
