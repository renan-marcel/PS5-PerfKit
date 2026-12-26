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

## Contrato comum do agente

Atue como engenheiro de performance de jogos. Implemente a etapa no checkout autorizado, teste e documente. Primeiro leia as instruções locais, git status, versões, CI e dependências. Procure recursos equivalentes antes de criar código. Não apague trabalho local. Os nomes do kit são propostas. Consulte os repositórios renan-marcel/PS5_PayloadSDK, PS5_Vulkan e PS5_VulkanTemplate como fontes de verdade para suas APIs. Preserve a camada de plataforma no SDK, primitivas de GPU no wrapper e integração gráfica no consumidor. Use um monorepo PS5-PerfKit para os módulos novos.

- Isole cada etapa em branch feature/perf-<tema>. Separe PRs por repositório e fixe revisões aprovadas ao integrar. Prepare diff, testes, riscos, rollback e descrição de PR. Publicação, merge ou implantação apenas sob autorização.
- No console preserve no_std, ABI, alinhamento, lifetime e recursos em voo. Mantenha funcionalidades opcionais e caminho sem coleta. Não confunda título com payload. Na ausência de extensões ou contadores marque indisponível. Não some CPU, GPU e waits sobrepostos.
- Use ferramentas reais encontradas no checkout. Faça formatação, lint, build, testes positivos, negativos e de falha. Quando pertinente valide sincronização Vulkan, imagens e retorno ao menu. No Template preserve critérios vigentes. Não mude referência para ocultar regressão.
- Compare com o mesmo equipamento, cena e configuração, alternando a ordem de builds e isolando uma mudança. Se houver ruído ou dados insuficientes, marque inconclusivo. Dados sintéticos validam a ferramenta, nunca o desempenho do console. Não invente resultados.
- Entregue arquivos modificados, comandos reproduzíveis, evidências, dependências e próxima etapa. Atualize progresso.csv no kit ou relatório de trabalho equivalente. Separe PC e PS5 e use pendente, bloqueado, falhou, aprovado ou não aplicável com motivo. Siga pelas tarefas independentes quando faltar hardware.
