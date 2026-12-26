# Relatório Comparativo A/B — Datasets Reais (`11-AB`)

Política: nenhum ganho é aprovado sem hardware compatível, mesmo cenário, mesma resolução, mesmo protocolo e qualidade visual intacta. Datasets de PS5 Fat e PC `llvmpipe` são preservados sem sobrescrita e explicitamente marcados como `INCOMPATIBLE` quando pareados entre si.

| Cenário | Baseline (Hardware / Build / Protocolo) | Candidata (Hardware / Build / Protocolo) | Veredito | Motivos |
|---|---|---|---|---|
| `orbitalstation.balanced` | PS5 fat (PlayStation 5 GPU (RADV NAVI21)) / `0929a32fd173` / 120+600x3 | PS5 fat (PlayStation 5 GPU (RADV NAVI21)) / `f9a32cd0aa99` / 0+54000x1 | **Incompatible** | protocol mismatch: 120+600x3 vs 0+54000x1 |
| `orbitalstation.extreme` | PS5 fat (PlayStation 5 GPU (RADV NAVI21)) / `0929a32fd173` / 120+600x3 | PS5 fat (PlayStation 5 GPU (RADV NAVI21)) / `f9a32cd0aa99` / 0+10x50 | **Incompatible** | protocol mismatch: 120+600x3 vs 0+10x50 |
| `orbitalstation.balanced` | PS5 fat (PlayStation 5 GPU (RADV NAVI21)) / `0929a32fd173` / 120+600x3 | llvmpipe (LLVM 19.1.7, 256 bits) / `733db8c46b25` / 2+6x3 | **Incompatible** | hardware mismatch: 'PS5 fat (PlayStation 5 GPU (RADV NAVI21))' vs 'llvmpipe (LLVM 19.1.7, 256 bits)' (cross-hardware comparison is invalid for performance approval); resolution mismatch: 3840x2160 vs 1920x1080; protocol mismatch: 120+600x3 vs 2+6x3 |
| `orbitalstation.extreme` | llvmpipe (LLVM 19.1.7, 256 bits) / `733db8c46b25` / 2+6x3 | llvmpipe (LLVM 19.1.7, 256 bits) / `733db8c46b25` / 0+1x50 | **Incompatible** | protocol mismatch: 2+6x3 vs 0+1x50 |

## Interpretação QA (`ps5-qa`)

- Todas as duplas existentes nos datasets reais de `C:\Dev\output` diferem em protocolo (`120+600x3` vs `0+54000x1` / `0+10x50`) ou em hardware (`PS5 Fat` vs `llvmpipe`). O comparador classificou **100% delas como `INCOMPATIBLE`**, impedindo falsos vereditos de ganho ou regressão.
- Todos os cinco estados (`IMPROVED`, `REGRESSED`, `STABLE`, `INCONCLUSIVE`, `INCOMPATIBLE`), além de detecção de viés de ordem A/B vs B/A, guarda de `p99`, qualidade visual divergente, denominador zero e `time_to_64_spp_ns`, estão cobertos pela suíte unitária em `crates/perfkit-analysis/src/ab.rs`.
