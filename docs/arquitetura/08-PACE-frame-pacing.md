# 08 · PACE — Frame Pacing Analyzer

## 1. Fórmulas adotadas

- **Estimador de percentis**: *Nearest-rank* (`idx = ceil(N * p / 100) - 1`, indexado em 0), idêntico ao `bench.py` e `PS5_VulkanTemplate/metrics/mod.rs`.
- **FPS médio**: `N * 1e9 / sum(interval_ns)` (baseado no tempo total medido, nunca na média harmônica/aritmética de `1/dt` individual).
- **1% Low / 0.1% Low**: inverso da média dos `k = ceil(N * q)` intervalos mais lentos (`1e9 / mean(slowest_k)`).
- **Dispersão**: desvio padrão amostral (`N - 1`) e **MAD** (*Median Absolute Deviation*: mediana de `|x_i - mediana|`, robusto a outliers extremos).
- **Histograma**: 32 faixas fixas de 2 ms (`0..2 ms` até `>= 62 ms`).
- **Detecção de Stutter**: `interval_ns > max(budget_ns * 1.5, median_ns * 2.0)`.
- **Detecção de Microstutter**: salto adjacente `|dt[i] - dt[i-1]| > max(2 ms, 0.25 * budget_ns)`.
- **Sequências lentas consecutivas**: maior corrida contínua com `interval_ns > budget_ns + budget_tolerance_ns` (limites de série `None` reiniciam a corrida para não ligar repetições distintas).
- **Orçamentos suportados**: `30`, `40`, `60`, `90`, `120 FPS` (e `Custom(fps)`), além de avaliação de cadência (`40 FPS em 60 Hz` = cadência desigual `2:1`, `40 FPS em 120 Hz` = cadência uniforme `3:3`).

## 2. Limitações estatísticas e semântica de apresentação

- **Tamanho mínimo de amostra para caudas**:
  - `p95`: mínimo `20` intervalos válidos.
  - `p99` e `1% Low`: mínimo `100` intervalos válidos.
  - `p99.9` e `0.1% Low`: mínimo `1.000` intervalos válidos.
  - Abaixo do mínimo, o campo permanece explicitamente `null` (`None`) acompanhado de aviso — nunca extrapolado.
- **Apresentação observada vs retorno de API**: capturas `ps5vk-benchmark-2` medem intervalos no loop de quadros / retorno de `vkQueuePresentKHR`, rotulados como `PresentationObservation::ApiReturnOnly`. Nenhum relatório atribui scanout físico de TV/monitor sem evidência de hardware dedicada.
