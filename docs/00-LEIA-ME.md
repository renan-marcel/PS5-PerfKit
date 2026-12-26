# PS5-PerfKit • Kit unificado de implementação

## Prompt mestre

Leia este guia e use os prompts numerados na pasta prompts. Implemente o PS5-PerfKit a partir de BASE. Se eu indicar um ID, execute apenas seu escopo e verifique os pré-requisitos antes. Trabalhe por etapas na ordem da tabela, uma alteração verificável por vez. Mantenha progresso.csv com revisão, resultados e pendências. Adapte o que já existir nos repositórios. Valide cada hipótese antes de propor mudanças estruturais. Use o relatório de experimento em modelos. Não execute cada tarefa duas vezes. Prompts-Consolidados.md é uma alternativa aos arquivos individuais.

## Como começar

1. Extraia o kit ao lado dos checkouts. Abra o CLI no projeto de destino e indique o caminho do kit. Se o destino ainda não existir, use uma pasta de trabalho vazia para o planejamento inicial e crie o monorepo local na etapa CORE.
2. Para ativar as skills de projeto siga [IA/Guia.md](IA/Guia.md). A instalação é opcional e pode ocorrer antes de BASE. A etapa AI integra as ferramentas reais aos adaptadores já fornecidos. Consulte [catálogo](IA/Catalogo.md).
3. Primeiro marco útil no PC — BASE, CORE, DATA, IMPORT, PACE e AB. Compare duas builds do mesmo aparelho antes de implementar o runtime inteiro. Para o MVP integrado complete até PILOT.
4. A fase posterior adiciona otimizações experimentais, desktop, MCP, integração contínua e pilotos. Use o mapa de dependências, sem exigir um piloto para testar módulos independentes. REL descreve a preparação da distribuição, sem publicação automática.

## Roteiro

| Nº | ID | Tema | Requer | Especialista sugerido |
|---|---|---|---|---|
| 01 | [BASE](prompts/01-BASE-inventario.md) | inventario | — | ps5-architect |
| 02 | [CORE](prompts/02-CORE-monorepo.md) | monorepo | BASE | ps5-architect |
| 03 | [DATA](prompts/03-DATA-contrato-dados.md) | contrato-dados | CORE | ps5-architect |
| 04 | [IMPORT](prompts/04-IMPORT-importador-vulkan.md) | importador-vulkan | DATA | ps5-qa |
| 05 | [TRACE](prompts/05-TRACE-runtime.md) | runtime | DATA | ps5-cpu |
| 06 | [CPU](prompts/06-CPU-cpu-profiler.md) | cpu-profiler | TRACE | ps5-cpu |
| 07 | [GPU](prompts/07-GPU-gpu-profiler.md) | gpu-profiler | TRACE | ps5-gpu |
| 08 | [PACE](prompts/08-PACE-frame-pacing.md) | frame-pacing | IMPORT | ps5-qa |
| 09 | [MEM](prompts/09-MEM-memory-analyzer.md) | memory-analyzer | TRACE | ps5-memory |
| 10 | [FREEZE](prompts/10-FREEZE-freeze-analyzer.md) | freeze-analyzer | CPU,GPU | ps5-stability |
| 11 | [AB](prompts/11-AB-comparacao.md) | comparacao | PACE | ps5-qa |
| 12 | [TOOLS](prompts/12-TOOLS-cli-relatorios.md) | cli-relatorios | AB,MEM,FREEZE | ps5-qa |
| 13 | [AI](prompts/13-AI-skills-personas.md) | skills-personas | TOOLS | ps5-architect |
| 14 | [PILOT](prompts/14-PILOT-vulkan-template.md) | vulkan-template | AI | ps5-qa |
| 15 | [THREAD](prompts/15-THREAD-thread-profiler.md) | thread-profiler | CPU | ps5-cpu |
| 16 | [IO](prompts/16-IO-streaming.md) | streaming | CPU,MEM | ps5-assets |
| 17 | [PSO](prompts/17-PSO-shader-pipeline.md) | shader-pipeline | GPU,IO | ps5-gpu |
| 18 | [TEX](prompts/18-TEX-texture-optimizer.md) | texture-optimizer | IO,GPU | ps5-assets |
| 19 | [ALLOC](prompts/19-ALLOC-memory-allocators.md) | memory-allocators | MEM,THREAD | ps5-memory |
| 20 | [JOBS](prompts/20-JOBS-job-system.md) | job-system | THREAD,ALLOC | ps5-cpu |
| 21 | [LIVE](prompts/21-LIVE-transporte.md) | transporte | TRACE,TOOLS | ps5-cpu |
| 22 | [DESK](prompts/22-DESK-performance-studio.md) | performance-studio | LIVE | ps5-architect |
| 23 | [MCP](prompts/23-MCP-servidor-mcp.md) | servidor-mcp | TOOLS,LIVE | ps5-architect |
| 24 | [ADVICE](prompts/24-ADVICE-advisor.md) | advisor | MCP,AI | ps5-architect |
| 25 | [CI](prompts/25-CI-regression-gate.md) | regression-gate | AB,AI | ps5-qa |
| 26 | [LONG](prompts/26-LONG-longshot.md) | longshot | PILOT,TEX,CI | ps5-stability |
| 27 | [REX](prompts/27-REX-rexglue.md) | rexglue | PILOT,JOBS,PSO,CI | ps5-recomp |
| 28 | [GAME](prompts/28-GAME-dead-space-piloto.md) | dead-space-piloto | REX | ps5-qa |
| 29 | [REL](prompts/29-REL-release.md) | release | DESK,ADVICE,CI,LONG,GAME | ps5-architect |

## Pontos de partida no GitHub

- [PS5_PayloadSDK heap.rs](https://github.com/renan-marcel/PS5_PayloadSDK/blob/HEAD/rust/ps5-platform/src/heap.rs) — investigar custo de realocação antes de modificar o alocador.
- [PS5_VulkanTemplate bench.py](https://github.com/renan-marcel/PS5_VulkanTemplate/blob/HEAD/rust/tools/bench.py) e [report.py](https://github.com/renan-marcel/PS5_VulkanTemplate/blob/HEAD/rust/tools/report.py) — preservar importação e comparar resultados sem colisões.
- [PS5_Vulkan](https://github.com/renan-marcel/PS5_Vulkan) — consultar R33–R36 sobre custo da própria instrumentação.

## Escopo

Este pacote fornece instruções e adaptadores de projeto. Runtime, aplicativo desktop, servidor MCP e validação de hardware são entregas futuras do roteiro. Os comandos das ferramentas de performance devem ser descobertos após implementação. Não habilite contas, rede ou perfis globais para usar o kit.

## Contrato comum do agente

Atue como engenheiro de performance de jogos. Implemente a etapa no checkout autorizado, teste e documente. Primeiro leia as instruções locais, git status, versões, CI e dependências. Procure recursos equivalentes antes de criar código. Não apague trabalho local. Os nomes do kit são propostas. Consulte os repositórios renan-marcel/PS5_PayloadSDK, PS5_Vulkan e PS5_VulkanTemplate como fontes de verdade para suas APIs. Preserve a camada de plataforma no SDK, primitivas de GPU no wrapper e integração gráfica no consumidor. Use um monorepo PS5-PerfKit para os módulos novos.

- Isole cada etapa em branch feature/perf-<tema>. Separe PRs por repositório e fixe revisões aprovadas ao integrar. Prepare diff, testes, riscos, rollback e descrição de PR. Publicação, merge ou implantação apenas sob autorização.
- No console preserve no_std, ABI, alinhamento, lifetime e recursos em voo. Mantenha funcionalidades opcionais e caminho sem coleta. Não confunda título com payload. Na ausência de extensões ou contadores marque indisponível. Não some CPU, GPU e waits sobrepostos.
- Use ferramentas reais encontradas no checkout. Faça formatação, lint, build, testes positivos, negativos e de falha. Quando pertinente valide sincronização Vulkan, imagens e retorno ao menu. No Template preserve critérios vigentes. Não mude referência para ocultar regressão.
- Compare com o mesmo equipamento, cena e configuração, alternando a ordem de builds e isolando uma mudança. Se houver ruído ou dados insuficientes, marque inconclusivo. Dados sintéticos validam a ferramenta, nunca o desempenho do console. Não invente resultados.
- Entregue arquivos modificados, comandos reproduzíveis, evidências, dependências e próxima etapa. Atualize progresso.csv no kit ou relatório de trabalho equivalente. Separe PC e PS5 e use pendente, bloqueado, falhou, aprovado ou não aplicável com motivo. Siga pelas tarefas independentes quando faltar hardware.
