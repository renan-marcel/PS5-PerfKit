# 03 · DATA — Contrato de Dados (`perfkit-session-1`)

## 1. Princípios

- **Unidades fixas**: todos os tempos em nanossegundos (`u64`), toda memória em bytes (`u64`).
- **Indisponibilidade explícita**: qualquer métrica não medida ou indisponível (`interval_ns` do quadro 0, `gpu_ns` sem timestamp query, `firmware` omitido, `direct_total_bytes` em payload) é serializada como `null` (`Option::None`) — **nunca convertida em `0`**.
- **Domínios de relógio explícitos**: `clock_source`, `clock_frequency_hz` e `clock_domain` são obrigatórios; `checked_domain_delta` recusa subtração entre domínios sem correlação (`monotonic_ns` vs `gpu_ticks` vs `raw_tsc_ticks`).
- **Compatibilidade com `ps5vk-benchmark-2`**: o campo `source_schema` + `source_sha256` rastreia a origem sem alterar ou sobrescrever capturas originais.
- **Rotulagem sintética**: fixtures sintéticas em `fixtures/synthetic/` carregam `"synthetic": true` e validam apenas o parser/analisador, nunca desempenho de hardware.

## 2. Limites de segurança

| Limite | Valor | Motivação |
|---|---|---|
| `MAX_JSON_BYTES` | 64 MiB | Previne exaustão de memória ao ler arquivos corrompidos |
| `MAX_SERIES` | 1.024 | Suporta testes de reabertura (50+ repetições) sem crescimento ilimitado |
| `MAX_FRAMES_PER_SERIES` | 200.000 | Suporta soaks de 15–60 min a 60 FPS (54.000–216.000 quadros) com folga |
| `MAX_EVENTS` | 1.000.000 | Captura detalhada `FULL` limitada |
| `MAX_PASSES` | 64 | Acima do limite atual de 31 passes de `ps5-vulkan::Timestamps` |

## 3. Política de migração

- Mudanças aditivas opcionais (campos `Option<T>` com `#[serde(default)]` e novos `TraceEventRecord::kind`) mantêm `perfkit-session-1` e preservam eventos desconhecidos sem perda.
- Mudanças de nome, unidade ou semântica incrementam `schema_version` (`perfkit-session-2`) e exigem função de migração explícita em `parse_and_validate`, nunca interpretação silenciosa.
