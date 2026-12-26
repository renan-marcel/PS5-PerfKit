# Relatório de Frame Pacing — Datasets Reais (`08-PACE`)

- **Total importado**: 147 arquivos `ps5vk-benchmark-2` (0 sobrescritas, 0 colisões de chave exata).
- **Estimador**: `nearest-rank` · **Mínimo para caudas**: `p95 >= 20`, `p99 / 1% Low >= 100`, `p99.9 / 0.1% Low >= 1.000`.
- **Apresentação**: `api_return_only` (intervalos do loop de quadros / retorno de API, sem telemetria física de scanout).

## Destaques PS5 Fat (`RADV NAVI21`, 3840x2160)

| Sessão | Build | Cenário | Meta | Amostras | FPS médio | 1% Low | 0.1% Low | p50 (ms) | p95 (ms) | p99 (ms) | p99.9 (ms) | MAD (ms) | Violações | Stutters | Microstutters | Máx. lentos consec. |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `ps5_67:a4e5b372743a` | `0929a32fd173` | `descriptorbenchmark.each` | 60 | 1800 | 59.94 | 58.79 | 56.41 | 16.683 | 16.719 | 16.783 | 17.728 | 0.0092 | 2 | 0 | 0 | 1 |
| `ps5_67:ce255bf0bb3b` | `0929a32fd173` | `multithreadrecording` | 60 | 1800 | 59.94 | 58.66 | 55.45 | 16.682 | 16.744 | 16.827 | 18.032 | 0.0134 | 3 | 0 | 0 | 1 |
| `ps5_67:05223dc4d3f7` | `0929a32fd173` | `orbitalstation.balanced` | 60 | 1800 | 59.94 | 59.03 | 56.18 | 16.682 | 16.718 | 16.733 | 17.646 | 0.0076 | 1 | 0 | 0 | 1 |
| `ps5_67:eff9baf114cb` | `0929a32fd173` | `orbitalstation.extreme` | 30 | 1800 | 37.58 | 29.77 | 28.91 | 33.357 | 33.395 | 33.417 | 34.350 | 0.0301 | 2 | 0 | 1455 | 1 |
| `ps5_67:09a7f5c13b31` | `0929a32fd173` | `orbitalstation.high` | 60 | 1800 | 59.94 | 58.99 | 56.07 | 16.682 | 16.716 | 16.738 | 17.664 | 0.0068 | 1 | 0 | 0 | 1 |
| `ps5_67:b7787db86513` | `0929a32fd173` | `orbitalstation.quality` | 60 | 1800 | 59.94 | 59.02 | 56.09 | 16.682 | 16.718 | 16.739 | 17.627 | 0.0069 | 1 | 0 | 0 | 1 |
| `ps5_67:827a4dc06d35` | `0929a32fd173` | `pipelinecache` | 60 | 1800 | 59.94 | 59.00 | 55.78 | 16.683 | 16.714 | 16.730 | 17.821 | 0.0046 | 3 | 0 | 0 | 1 |
| `ps5_67:bbdd88e4fa9d` | `0929a32fd173` | `raytracingao` | 60 | 1800 | 59.94 | 59.08 | 55.39 | 16.683 | 16.713 | 16.725 | 18.031 | 0.0043 | 2 | 0 | 0 | 1 |
| `ps5_67:01932c1bc0b9` | `0929a32fd173` | `raytracingreflections.most` | 60 | 1800 | 59.94 | 59.20 | 56.97 | 16.683 | 16.712 | 16.729 | 17.504 | 0.0040 | 0 | 0 | 0 | 0 |
| `ps5_67:a7a49ba2e3ae` | `0929a32fd173` | `ssao` | 60 | 1800 | 59.94 | 59.09 | 56.14 | 16.683 | 16.713 | 16.728 | 17.749 | 0.0042 | 3 | 0 | 0 | 1 |
| `ps5_67:607a354ddcc8` | `0929a32fd173` | `ssr` | 60 | 1800 | 59.94 | 58.99 | 56.23 | 16.683 | 16.710 | 16.727 | 17.659 | 0.0044 | 1 | 0 | 0 | 1 |
| `ps5_15min:abae47550c2b` | `f9a32cd0aa99` | `orbitalstation.balanced` | 60 | 53999 | 59.94 | 58.93 | 55.69 | 16.682 | 16.718 | 16.737 | 17.789 | 0.0067 | 70 | 0 | 2 | 1 |
| `ps5_reopen:b98695cbd93e` | `f9a32cd0aa99` | `orbitalstation.extreme` | 30 | 450 | 47.50 | 23.70 | indisponível | 16.698 | 36.851 | 41.773 | indisponível | 16.4620 | 28 | 0 | 305 | 1 |

## Verificação de guarda de tamanho mínimo (PC `llvmpipe` série curta `2+6x3`)

As séries curtas de PC (`18` intervalos medidos) têm `p95`, `p99`, `p99.9`, `1% Low` e `0.1% Low` explicitamente marcados como `indisponível` (nunca extrapolados).

- Exemplo `orbitalstation.balanced` (`733db8c46b25`): amostras=18, p50=244.184 ms, p95=indisponível, p99=indisponível, avisos=presentation_observation=api_return_only: timings reflect frame-loop/API intervals, not physical display scanout; insufficient samples for p95 (have 18, require >= 20); insufficient samples for p99 and 1% low (have 18, require >= 100); insufficient samples for p99.9 and 0.1% low (have 18, require >= 1000).
