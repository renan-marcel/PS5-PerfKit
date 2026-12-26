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
