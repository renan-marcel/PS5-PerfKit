# Relatório Consolidado — Marco 2 (Runtime + Profilers + CLI + IA)

- **Etapas concluídas no host**: `05-TRACE`, `06-CPU`, `07-GPU`, `09-MEM`, `10-FREEZE`, `12-TOOLS`, `13-AI`
- **Validação física no PS5**: mantida como **`pendente`** até disponibilidade do console
- **Repositórios irmãos**: `PS5_PayloadSDK`, `PS5_Vulkan` e `PS5_VulkanTemplate` permaneceram **100% inalterados**
- **Merges automáticos**: **nenhum** (`main` permanece intacta em `4db7821`)

---

## 1. Resumo das etapas do Marco 2

| Etapa | Branch | Principais entregas verificadas |
|---|---|---|
| `05-TRACE` | `feature/perf-runtime` | `perfkit-trace` (`#![no_std]`): `ProducerRing<CAP, SUM>` SPSC lock-free com padding de cache line (`#[repr(align(64))]`), `StaticNameTable`, `TraceRecord` binário de 40 bytes, modos `Off`/`Summary`/`Full`, perda declarada, desconexão segura e `trace_bench`. |
| `06-CPU` | `feature/perf-cpu-profiler` | Escopos RAII em Rust (`CpuScope`, `WaitScope`), C11 explícito (`perfkit_scope_begin`/`end`), C++20 RAII (`perfkit::ScopedZone`), e `perfkit-analysis::cpu` (inclusivo sem dupla contagem em recursão, exclusivo, trabalho vs espera vs wall time em união de intervalos, caminho crítico, migração por `task_id` e exclusão de escopos incompletos). |
| `07-GPU` | `feature/perf-gpu-profiler` | `perfkit-trace::gpu` (`GpuProfiler<SLOTS, MAX_PASSES>`: validação `timestampValidBits`/`timestampPeriod`, wrap 32-bit, 2+ slots em voo com leitura estritamente pós-fence sem `wait_idle`, cache de nomes de passe com invalidação dinâmica, união de passes sobrepostos) + adaptador isolado GPL `adapters/ps5-vulkan` (`#![no_std]`, FreeBSD verificado). |
| `09-MEM` | `feature/perf-memory-analyzer` | `perfkit-trace::memory` (`MemoryTracker` sem recursão de alocador, `parent_id` para subalocações) + `perfkit-analysis::memory` (Payload sem `direct.total`, Título com memória direta, falha parcial, fragmentação e distinção entre `WarmupCacheRetention` e `SuspectedLeak` multiciclo). |
| `10-FREEZE` | `feature/perf-freeze-analyzer` | `perfkit-trace::freeze` (`FreezeJournal` lock-free, 5 marcos `started/recorded/submitted/confirmed/presented`, heartbeats por thread, `FreezeJudge` 2 s deduplicado com recuperação) + `perfkit-analysis::freeze` (dump sem aguardar lock do produtor travado, diferenciação CPU/fence/present/perda de telemetria e lacuna explícita de estágio GPU). |
| `12-TOOLS` | `feature/perf-cli-relatorios` | `perfkit-cli` unificado (`import`, `summary`, `compare`, `marco1-reports`), códigos de saída `0/1/2/3/4`, HTML offline escapado, CSV protegido contra fórmulas, Unicode UTF-8 e Perfetto JSON com trilhas CPU (`pid=1`) e GPU (`pid=2`) separadas quando não calibradas. |
| `13-AI` | `feature/perf-skills-personas` | `tools/install_ai_adapters.py` (58 adaptadores Codex + Claude com comandos reais de `perfkit-cli`), `skills/README.md` & `agents/README.md` (`MIT`) e `tests/test_ai_adapters.py` (materialização em projeto descartável, frontmatter, TOML, proteção contra colisão, seleção positiva/negativa e política sem captura). |

---

## 2. Próximo marco recomendado

- **Validação física no console PS5** (quando o hardware estiver conectado): sonda `CORE-CLOCK` (R34), `14-PILOT` no `PS5_VulkanTemplate` (mediante autorização explícita de alterações no repositório irmão), e pares A/B reais alternados (`A/B` e `B/A`).
- **Continuidade independente no host** (se desejar avançar antes do console): `15-THREAD`, `16-IO`, `17-PSO`, `18-TEX`, `19-ALLOC`, `20-JOBS`, `21-LIVE`, `22-DESK` (Performance Studio Avalonia completo), `23-MCP`, `24-ADVICE`, `25-CI`.
