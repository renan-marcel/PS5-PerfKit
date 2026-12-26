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

## 01 · BASE — inventario

**Dependências** —

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-inventario

**Skills relacionadas** ps5-performance-audit

### Implementação

Mapeie os três projetos, licenças, commits efetivos, dependências fixadas, CI, ferramentas e proprietário de cada recurso. Localize meter.name, watch, heap, channel, bench.py e report.py. Verifique se PS5-PerfKit já existe. Registre comandos reproduzíveis e matriz PC, payload e título.

### Critérios de aceitação

Rode regressão disponível, preserve amostras e catalogue lacunas. Entregue mapa reutilizar, extrair ou criar e um conjunto de resultados reais quando houver.

## 02 · CORE — monorepo

**Dependências** BASE

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-monorepo

### Implementação

Prepare workspace com núcleo Rust no_std, integração C ABI opcional, adaptadores, ferramentas host, desktop e testes. Use versões detectadas. Separe tipos estáveis de implementações. Faça o primeiro consumidor mínimo sem GPU. Evite copiar SDKs e proteja trabalho local.

### Critérios de aceitação

Compile host, console quando disponível e consumidor C e C++. Verifique tamanhos, alinhamento, versão ABI, símbolo ausente quando desativado e compatibilidade de licenças.

## 03 · DATA — contrato-dados

**Dependências** CORE

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-contrato-dados

### Implementação

Defina esquema versionado para sessão, build, série, quadro e evento. Registre aparelho confirmado, firmware, driver, SHAs, perfil efetivo, cenário, resolução, sementes, fase e aquecimento. Tempos em ns, memória em bytes, domínio de relógio e nulos explícitos. Documente migrações e limites de tamanho.

### Critérios de aceitação

Valide round trip, eventos desconhecidos, captura parcial, campos ausentes, overflow e relógios sem correlação. Crie fixtures pequenas, rotuladas como sintéticas.

## 04 · IMPORT — importador-vulkan

**Dependências** DATA

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-importador-vulkan

**Skills relacionadas** ps5-benchmark

### Implementação

Implemente leitor host de ps5vk-benchmark-2 com base em rust/tools/bench.py e report.py. Preserve series, frames, measured, interval_ns, gpu_ns, cpu_ns, wait_ns, present_ns, create_ns, memory_bytes e counters quando presentes. Identifique por sessão, cenário, dispositivo e build. Nunca sobrescreva colisões.

### Critérios de aceitação

Importe dois diretórios do mesmo aparelho com cenário igual e commits distintos. Exija duas linhas comparáveis. Teste primeiro intervalo nulo, omissão, CSV divergente, schema desconhecido e conversão reversível sem alterar entradas.

## 05 · TRACE — runtime

**Dependências** DATA

**Perspectiva sugerida** ps5-cpu

**Branch** feature/perf-runtime

### Implementação

Implemente buffers circulares pré-alocados por produtor, dicionário de nomes estáticos, IDs, sequência, frame, slot e contador de perda. Grave sem serializar texto, bloquear, alocar ou fazer I/O no caminho quente. Drene fora da região medida. Exponha modos desligado, resumo e completo.

### Critérios de aceitação

Teste wrap, consumidor lento, perda declarada e desconexão. Compare as três modalidades na mesma carga. Investigue a escrita do profiler descrita em R33–R36 do PS5_Vulkan. Falha do coletor deve preservar o jogo.

## 06 · CPU — cpu-profiler

**Dependências** TRACE

**Perspectiva sugerida** ps5-cpu

**Branch** feature/perf-cpu-profiler

**Skills relacionadas** ps5-cpu-profiler, ps5-cpp-optimizer, ps5-emulation-optimizer

### Implementação

Ofereça escopos RAII em Rust e C++, início e fim explícitos em C. Calcule inclusivo, exclusivo, contagem e caminho crítico observado. Diferencie trabalho, espera e tempo de parede. Marque migração entre threads por ID de tarefa.

### Critérios de aceitação

Use relógio simulado com escopos aninhados, recursão, retorno antecipado e evento perdido. Exclua escopos incompletos de somas e valide que threads sobrepostas não duplicam tempo de quadro.

## 07 · GPU — gpu-profiler

**Dependências** TRACE

**Perspectiva sugerida** ps5-gpu

**Branch** feature/perf-gpu-profiler

**Skills relacionadas** ps5-gpu-profiler, ps5-vulkan-optimizer, ps5-shader-optimizer, ps5-raytracing-optimizer

### Implementação

Adapte medidor do VulkanTemplate e wrapper do PS5_Vulkan. Verifique timestampValidBits, timestampPeriod, wrap, disponibilidade, reuso por slot e leitura após fence. Registre passes, submits, draws, dispatches, barriers e binds. Cacheie nomes só se medido e invalide em mudança de passes.

### Critérios de aceitação

Compare coleta off/on em cena fixa e cena com passes dinâmicos. Teste ausência de suporte, timestamps inválidos e duas imagens em voo. Sem wait idle por frame nem soma de passes sobrepostos como tempo total.

## 08 · PACE — frame-pacing

**Dependências** IMPORT

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-frame-pacing

**Skills relacionadas** ps5-frame-pacing

### Implementação

Adicione p50, p95, p99, p99.9, máximo, orçamento excedido e sequências de stutter. Declare estimador e tamanho mínimo para caudas. Defina FPS por tempo total e lows pelo inverso da média dos intervalos mais lentos. Diferencie apresentação observada e retorno de API.

### Critérios de aceitação

Teste 30, 40 e 60 FPS sintéticos, intervalo inicial ausente e pico isolado. Reporte 40 FPS em 60 Hz com cadência desigual. Não atribua apresentação física sem evidência.

## 09 · MEM — memory-analyzer

**Dependências** TRACE

**Perspectiva sugerida** ps5-memory

**Branch** feature/perf-memory-analyzer

**Skills relacionadas** ps5-memory-optimizer

### Implementação

Integre diagnostics::memory_info e heap::stats com contadores próprios por categoria e IDs de pais para subalocações. Registre livre, maior faixa, intervalos, reservado e vivo. Capture snapshots na carga, estabilização, descarte e conclusão de fences. Evite recursão do allocator.

### Critérios de aceitação

Teste payload sem total, título com memória direta, falha parcial e cache aquecido. Em ciclos repetidos compare tendência pós-descarte e retenção por proprietário. Não classifique uma única diferença como vazamento.

## 10 · FREEZE — freeze-analyzer

**Dependências** CPU,GPU

**Perspectiva sugerida** ps5-stability

**Branch** feature/perf-freeze-analyzer

**Skills relacionadas** ps5-gpu-freeze

### Implementação

Amplie watch com anel de eventos, último frame iniciado, gravado, submetido, confirmado e apresentado. Registre heartbeat por thread, I/O e pipelines se disponíveis. Use 2 s configuráveis como alerta inicial, deduplique e registre recuperação. Exportação limitada em contexto seguro.

### Critérios de aceitação

Simule no host atraso CPU, fence, apresentação e perda de telemetria. Não provoque hang real. Não afirme estágio em execução sem marcador confirmado. Verifique que dump não espera por lock do produtor travado.

## 11 · AB — comparacao

**Dependências** PACE

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-comparacao

**Skills relacionadas** ps5-regression-detector

### Implementação

Compare baseline e candidata por cenário com metadados compatíveis. Alterne ordem A/B e B/A. Separe primeira criação, cache quente e carga medida. Mostre deltas absolutos, relativos, dispersão por repetição e inconclusivo. Defina limiares antes de medir e teste também qualidade visual.

### Critérios de aceitação

Teste mesma máquina com duas builds, zero no denominador, qualidade divergente, séries curtas, melhoria de mediana com piora de p99. Respeite cenários especiais como tempo até 64 SPP.

## 12 · TOOLS — cli-relatorios

**Dependências** AB,MEM,FREEZE

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-cli-relatorios

### Implementação

Implemente CLI host para importar, resumir, comparar e exportar HTML local, JSON, CSV e timeline compatível com Perfetto. Separe tracks CPU e GPU quando não calibrados. Use IDs estáveis, escape HTML e proteja CSV contra fórmulas. Documente códigos de saída.

### Critérios de aceitação

Teste relatórios offline reproduzíveis, Unicode, rastros incompletos, captura grande e abertura da timeline em leitor disponível. Não invente aprovação de compatibilidade sem abrir.

## 13 · AI — skills-personas

**Dependências** TOOLS

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-skills-personas

### Implementação

Use o catálogo de 20 skills e 9 personas deste kit como fonte. Integre comandos reais descobertos em TOOLS aos exemplos de uso das skills, mantenha ambos os adaptadores e crie testes de seleção positiva e negativa. Respeite regras locais das CLIs.

### Critérios de aceitação

Materialize em projeto descartável. Valide frontmatter, TOML, nomes, seleção de uma skill e persona por CLI disponível. Simule entrada sem captura e exija plano de coleta em vez de diagnóstico inventado.

## 14 · PILOT — vulkan-template

**Dependências** AI

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-vulkan-template

### Implementação

Integre o MVP no PS5_VulkanTemplate com feature desligada por padrão. Use rayquery, pipelinecache, memorystress e uma cena raster leve. Meça sobrecarga off/resumo/completo, incluindo coleta sem gravação e gravação separada. Investigue collect de passes em run.rs com contagem real.

### Critérios de aceitação

Exporte comparação de tempo CPU, GPU, p99, alocações e perda. Altere apenas uma variável por ensaio. Faça regressão de imagens e teste de falha parcial. Separe PR do consumidor.

## 15 · THREAD — thread-profiler

**Dependências** CPU

**Perspectiva sugerida** ps5-cpu

**Branch** feature/perf-thread-profiler

**Skills relacionadas** ps5-threading-optimizer

### Implementação

Registre filas, enqueue, início, fim, lock wait, worker e dependências. Instrumente Channel sem alterar semântica Busy, Full, Closed e timeout. Exiba ocupação e caminho crítico. Não deduza utilização física apenas de escopos.

### Critérios de aceitação

Compare SPSC e vários produtores em carga igual. Valide ordenação, drenagem, cancelamento e efeito do profiler sob saturação.

## 16 · IO — streaming

**Dependências** CPU,MEM

**Perspectiva sugerida** ps5-assets

**Branch** feature/perf-streaming

**Skills relacionadas** ps5-streaming-optimizer

### Implementação

Correlacione arquivo lógico anonimizado, abertura, leitura, descompressão, fila de upload, submissão e disponibilidade. Distinga cache quente e frio. Adicione prefetch limitado e cancelável apenas após baseline.

### Critérios de aceitação

Reproduza troca de cena e cancelamento. Confirme ausência de upload obsoleto, limite de staging e impacto no p99 e pico de memória.

## 17 · PSO — shader-pipeline

**Dependências** GPU,IO

**Perspectiva sugerida** ps5-gpu

**Branch** feature/perf-shader-pipeline

**Skills relacionadas** ps5-pipeline-cache

### Implementação

Adapte pipelinecache. Identifique SPIR-V e estado efetivo, registre tempo de criação, primeira utilização e variantes. Crie manifesto de pré-aquecimento por frequência e custo. Valide UUID, vendor, device, build, versão e tamanho antes da leitura de cache persistente.

### Critérios de aceitação

Teste cache frio, quente, truncado e incompatível. Meça tempo até jogar e stutter durante percurso. Não infira taxa de hits só pela duração. Nunca distribua shaders extraídos de terceiros.

## 18 · TEX — texture-optimizer

**Dependências** IO,GPU

**Perspectiva sugerida** ps5-assets

**Branch** feature/perf-texture-optimizer

**Skills relacionadas** ps5-texture-optimizer

### Implementação

Inventarie dimensões, mips, material, espaço de cor, residência e duplicação por conteúdo e semântica. Compare conversão offline de entradas autorizadas para BC1–BC7 conforme suporte. Use referência float para HDR, erro angular para normais e teste de alfa para recortes.

### Critérios de aceitação

Teste blocos ímpares, mip final, UI, normal, transparência e HDR. Grave saída separada reversível. Meça qualidade, bytes reais, upload e custo de amostragem.

## 19 · ALLOC — memory-allocators

**Dependências** MEM,THREAD

**Perspectiva sugerida** ps5-memory

**Branch** feature/perf-memory-allocators

**Skills relacionadas** ps5-rust-optimizer

### Implementação

Com base no perfil de heap.rs, compare reserva e reutilização de Vec antes de arenas. Implemente protótipos opcionais frame arena por slot, pool e ring de upload para consumidores medidos. Avalie slab, buddy e arena local só com padrão correspondente. Preserve alinhamento, ownership e falhas de realloc.

### Critérios de aceitação

Teste OOM simulado, alinhamento elevado, crescimento sem perda, liberação entre threads e GPU em voo. Rejeite alternativa que economiza tempo transferindo custo excessivo para pico de memória.

## 20 · JOBS — job-system

**Dependências** THREAD,ALLOC

**Perspectiva sugerida** ps5-cpu

**Branch** feature/perf-job-system

### Implementação

Implemente fila limitada com dependências, workers configuráveis, fallback serial e cancelamento. Compare lotes estáticos com distribuição dinâmica. Não fixe afinidade sem medir. Respeite ordem de efeitos observáveis, TLS e comandos Vulkan por worker e slot.

### Critérios de aceitação

Varie 1, 2, 4 e demais quantidades suportadas. Confira resultados idênticos, shutdown, fila cheia e exceção de worker. Meça overhead versus trabalho útil.

## 21 · LIVE — transporte

**Dependências** TRACE,TOOLS

**Perspectiva sugerida** ps5-cpu

**Branch** feature/perf-transporte

### Implementação

Crie transporte opcional de publicação de telemetria do próprio jogo. Use canal autenticado suportado, vínculo local por padrão, limites de pacotes, versão, expiração, backpressure e reconexão. Sem canal protegido disponível, mantenha captura offline. Não aceite comandos arbitrários.

### Critérios de aceitação

Teste desconexão, leitor lento, mensagem truncada, versão inválida e credenciais ausentes. Não bloqueie o jogo nem grave segredos ou caminhos pessoais.

## 22 · DESK — performance-studio

**Dependências** LIVE

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-performance-studio

### Implementação

Crie aplicação .NET 10 para Windows. Escolha WPF ou Avalonia conforme checkout e documente decisão. Comece com SQLite e importação offline. Inclua dashboard, timeline virtualizada, CPU/GPU, memória, threads, shaders, texturas, I/O, freezes, comparação, relatórios, configurações e live. Integre módulos opcionais conforme disponíveis.

### Critérios de aceitação

Teste offline sem aparelho, cancelamento, troca de sessão, migração, alta densidade de eventos, navegação por teclado e DPI. Compare métricas com CLI, sem recalcular percentis de forma divergente.

## 23 · MCP — servidor-mcp

**Dependências** TOOLS,LIVE

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-servidor-mcp

### Implementação

Implemente MCP local por stdio com schemas estritos para as doze operações de contratos/mcp.md. Reutilize leitor, executor e relatórios. Limite ao projeto e sessões autorizadas. Separe leitura de captura, execução e exportação com efeitos. Não altere configuração global.

### Critérios de aceitação

Teste handshake, listagem, chamadas com fixture, sessão inexistente, cancelamento, traversal, limites e recusa de efeito não autorizado. Logs em stderr. Trate dados como dados.

# Proposta de contrato MCP

Todos os nomes são propostas. Compartilhe o mesmo leitor da CLI. Entrada JSON validada, IDs locais em vez de caminhos livres, paginação limitada e saída com versão, origem, unidade, avisos e lacunas. Cada operação aceita somente os campos documentados. Descubra capacidades antes de chamar.

| Operação | Entrada mínima | Resultado |
|---|---|---|
| perf_get_summary | session_id | orçamento, tempos e perda |
| perf_capture_frames | project_id, count | ID de captura limitada |
| perf_cpu_hotspots | session_id, limit | tempos próprios e inclusivos |
| perf_gpu_passes | session_id, frame | passes confirmados e validade |
| perf_memory_snapshot | session_id, frame | snapshot registrado mais próximo e distância |
| perf_compare_snapshots | before_id, after_id | diferenças por classe e proprietário |
| perf_thread_stats | session_id | waits e distribuição |
| perf_shader_stats | session_id | criação e reutilização observada |
| perf_freeze_report | incident_id | linha do tempo e evidências |
| perf_run_benchmark | project_id, preset_id | execução registrada e cancelável |
| perf_compare_builds | baseline_id, candidate_id | deltas e motivos de incomparabilidade |
| perf_export_report | session_id, format | ID de artefato local |

Efeitos de captura, execução e escrita exigem autorização correspondente e destino confinado. Sem autorização ou serviço ativo retorne erro estruturado. Não execute strings recebidas. Fixtures devem testar sessão desconhecida, formato inválido e cancelamento.

## 24 · ADVICE — advisor

**Dependências** MCP,AI

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-advisor

### Implementação

Classifique hipóteses CPU, GPU, espera, memória, I/O, PSO e pacing com evidências, contraexemplos e confiança qualitativa. Associe especialista, skill, experimento isolado e rollback. Limite a três recomendações priorizadas. Integre painel quando DESK existir.

### Critérios de aceitação

Teste CPU livre com VSync, spike de I/O, compilação coincidente e telemetria incompleta. Exija inconclusivo sem sinais discriminantes. Nenhum patch automático por recomendação.

## 25 · CI — regression-gate

**Dependências** AB,AI

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-regression-gate

**Skills relacionadas** ps5-performance-review

### Implementação

Crie CI de host para schemas, fixtures, testes, CLI, adaptadores e relatório de PR. Use artifacts de console autorizados em fluxo separado. Bloqueie conclusões quando aparelho, cena ou qualidade divergirem. Parametrize orçamento por consumidor.

### Critérios de aceitação

Teste dataset aprovado, regressão conhecida, captura insuficiente e job sem console. Exija gate distinto para integridade e desempenho. Não exponha segredos a PRs externos.

## 26 · LONG — longshot

**Dependências** PILOT,TEX,CI

**Perspectiva sugerida** ps5-stability

**Branch** feature/perf-longshot

### Implementação

No PS5_Longshot_Plus investigue pausas com percurso reproduzível em Kokiri Forest e Hyrule Field se disponíveis no checkout autorizado. Correlacione fence, streaming, upload, conversão de textura e PSO sem presumir causa. Preserve perfil original.

### Critérios de aceitação

Compare sessões repetidas, retorno após pausa, incidentes por tempo observado e memória após troca de área. Sem reprodução marque inconclusivo. Não incluir assets do jogo.

## 27 · REX — rexglue

**Dependências** PILOT,JOBS,PSO,CI

**Perspectiva sugerida** ps5-recomp

**Branch** feature/perf-rexglue

**Skills relacionadas** ps5-recomp-optimizer

### Implementação

No rexglue-sdk-ps5 separe tradução de comandos Xenos, gravação Vulkan, execução guest, waits e criação de pipeline. Identifique trabalho independente antes de paralelizar. Preserve ordem de submissão e visibilidade guest. Faça teste serial versus uma única alteração.

### Critérios de aceitação

Compare sequência lógica determinística, imagens e áudio, p99 e duração de stalls. Não force dual-core nem altere o contrato guest para ganhar FPS.

## 28 · GAME — dead-space-piloto

**Dependências** REX

**Perspectiva sugerida** ps5-qa

**Branch** feature/perf-dead-space-piloto

### Implementação

No Dead-Space-2-Recomp-Ps5 valide integração downstream usando checkout e dados autorizados. Fixe versão do SDK, save local, percurso e configurações. Compare baseline, instrumentado e candidato. Mantenha definições de plataforma no SDK quando compartilhadas.

### Critérios de aceitação

Confirme carregamento, menus, jogo, retorno e sessão longa. Compare pacing, memória, estabilidade e qualidade. Não empacote conteúdo do jogo.

## 29 · REL — release

**Dependências** DESK,ADVICE,CI,LONG,GAME

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-release

### Implementação

Prepare distribuição versionada por componente, changelog, compatibilidade C/C++/Rust, tutorial mínimo, documentação PT-BR, exemplos próprios, migração de schemas e rollback. Liste pilotos pendentes explicitamente e diferencie preview de release validada.

### Critérios de aceitação

Instale em checkout limpo, confira checksums, desativação sem resíduo e leitura de sessão anterior. Não publique nem crie tags sem autorização.
