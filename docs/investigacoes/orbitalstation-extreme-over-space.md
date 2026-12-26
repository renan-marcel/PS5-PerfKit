# Investigação Técnica — Passes `over space` em `orbitalstation.extreme`

- **Perspectivas**: `ps5-gpu`, `ps5-render`, `ps5-architect`
- **Evidência real utilizada**:
  - `C:\Dev\output\scen\ps5\orbitalstation.extreme.json` (PS5 Fat, `RADV NAVI21`, 3840x2160, protocolo `120+600x3`, commit `0929a32f`, camada `67563915`)
  - `C:\Dev\output\scen\ps5-reopen\orbitalstation.extreme.json` (PS5 Fat FW `13.60`, protocolo `0+10x50`, commit `f9a32cd0`, camada `67563915`)
- **Código inspecionado (somente leitura; zero alterações no `PS5_VulkanTemplate`)**:
  - `PS5_VulkanTemplate/rust/crates/app/src/traced.rs`
  - `PS5_VulkanTemplate/rust/crates/app/src/denoise.rs`
  - `PS5_VulkanTemplate/shaders/glsl/rust/denoise/space.comp`

---

## 1. Mapa quantitativo dos 4 passes `over space` (PS5 Fat 4K)

No dataset `120+600x3` (`0929a32f`), o tempo mediano total de GPU em `orbitalstation.extreme` é **26,58 ms** (meta 30 FPS = 33,33 ms). No dataset `0+10x50` (`f9a32cd0`), é **25,78 ms** (`p99 = 26,51 ms`).

| Passagem (nome completo) | Resolução | Execuções / quadro (`Kernel::Holes`) | Pixel-iterações / quadro | p50 (`120+600x3`) | p99 (`120+600x3`) | Participação GPU | p50 (`0+10x50`) |
|---|---|---:|---:|---:|---:|---:|---:|
| `sun, over space` | `1920x1080` | **2** (`holes = 2`) | 4,15 M | **3,973 ms** | 4,355 ms | **15,0%** | 3,886 ms |
| `near, over space` | `1280x720` | **3** (`holes = 3`) | 2,76 M | **4,012 ms** | 4,127 ms | **15,1%** | 3,879 ms |
| `bounced, over space` | `960x540` | **3** (`holes = 3`) | 1,56 M | **3,961 ms** | 4,403 ms | **14,9%** | 3,863 ms |
| `mirrored, over space` | `1280x720` | **3** (`holes = 3`) | 2,76 M (+ loop `signal` 3x3) | **3,909 ms** | 4,288 ms | **14,7%** | 3,783 ms |
| **Subtotal `over space` (4 passes)** | — | **11 dispatches compute** | **11,23 M** | **15,855 ms** | — | **~59,7%** | **15,411 ms** |

Para comparação, os 4 passes de ray tracing (`sun's rays`, `near rays`, `bounced rays`, `mirrored rays`) somam apenas **2,184 ms (~8,2%)** e os 4 passes temporais (`* over time`) somam **1,835 ms (~6,9%)**. O denoiser espacial custa **7,3x mais que o próprio lançamento de raios**.

---

## 2. Achado crítico: invariância de tempo frente a 2,66x menos pixels

Observação direta nos números acima:
- `bounced, over space` (`960x540`, 3 iterações = **1,56 M** pixel-iterações) leva **3,961 ms**.
- `sun, over space` (`1920x1080`, 2 iterações = **4,15 M** pixel-iterações — **2,66x mais trabalho de pixel**) leva **3,973 ms**.

### Evidências estáticas no código (`denoise.rs` + `space.comp`)

1. **Recursos intermediários excessivos e um render target não utilizado (`denoise.rs:84-90`)**:
   - Cada `Denoiser` aloca **8 imagens próprias**: `times[2]` (`RGBA16F`, 8 B/px), `guides[2]` (`RGBA32F`, **16 B/px**), `reasons` (`R32F`, 4 B/px) e `spaces[3]` (`RGBA16F`, 8 B/px) = **84 bytes/pixel** (além da imagem `signal` em `Answer`).
   - Em `orbitalstation` (`Path::Frames`, `traced.rs:193`), o ping-pong espacial usa apenas `spaces[1]` e `spaces[2]`. **`spaces[0]` é alocado em todos os 4 denoisers e nunca é escrito/lido** (`Path::Rays` só é usado no laboratório isolado `raytracingdenoiser`).
2. **Amostragem de G-buffer 4K com stride crescente (`space.comp:64-99`)**:
   - Em cada iteração `at ∈ {0, 1, 2}`, o laço `5x5` (`reach = 2`) executa `start(other, size, there)` para até 24 vizinhos, lendo `depths` e `normals` na resolução **4K (`3840x2160`)**.
   - Para `bounced` (`by = 4`), `spacing = 1, 2, 4` em `960x540` vira saltos de **4, 8 e 16 pixels no G-buffer 4K**, destruindo localidade de cache L1/L2 (o custo passa a ser dominado por latência de memória/TLB e stalls de cache, não por contagem bruta de pixels).
   - Além disso, o laço de variância `3x3` (`kind == 2`, `space.comp:59-72`) faz 9 `texelFetch` extras por iteração antes do `5x5`, totalizando **33+ leituras de `noisy` + 25 chamadas `start()` (50+ leituras de G-buffer 4K) + ~72 transcendentais (`exp`/`pow`) por pixel por iteração**.
3. **Barreiras produtor/consumidor por iteração (`denoise.rs:274-281`)**:
   - Cada iteração emite `READ -> COMPUTE_STORAGE`, dispatch `space.comp` (`8x8`) e `COMPUTE_STORAGE -> READ`. Em `orbitalstation.extreme`, são **11 dispatches** e **22 transições de layout/barreira** apenas para `over space`, com sincronização sequencial entre iterações e potencialmente `CACHE_FLUSH_AND_INV_TS_EVENT` + `WAIT_REG_MEM64` (achado R70) drenando o pipeline compute entre cada iteração.
4. **Dependências entre passes**:
   - `sun, over space`, `near, over space` e `bounced, over space` dependem apenas de seus respectivos `over time` + G-buffer 4K (somente leitura) e são **mutuamente independentes entre si** antes do pass `light` (`3840x2160`).
   - `mirrored, over space` roda após `light` e depende de `mirrored, over time` + `signal` + `surfaces` + G-buffer 4K, alimentando `finish`.

---

## 3. Hipóteses de otimização avaliadas (não implementadas — exigem A/B com `compare.py`)

| Técnica avaliada | Viabilidade | Impacto estimado (hipótese) | Risco visual / técnico | Próximo experimento discriminante |
|---|---|---|---|---|
| **1. Downsampled G-buffer (depth+normal) na resolução do denoiser** | Alta | Alto (elimina cache thrashing 4K em `start(other)`) | Baixo (bordas finas a verificar com `compare.py`) | Medir `bounced, over space` usando depth/normal reduzido (1/2 ou 1/4) vs 4K |
| **2. Pass Fusion / Agrupamento de barreiras entre sinais independentes** | Alta | Médio–Alto (executar iteração `k` de `sun` + `near` + `bounced` antes de uma única barreira compute->read, reduzindo flushes de 11 para 3) | Baixo (semântica idêntica; prova de independência trivial) | Comparar 3 barreiras compartilhadas vs 11 barreiras individuais no PS5 |
| **3. Redução de bandwidth + eliminação de `spaces[0]` e `R32G32B32A32F` em `guides`** | Alta | Médio em VRAM/bandwidth (`R16G16B16A16F` ou pack normal+depth; remover `spaces[0]` quando `Path::Frames`) | Baixo (validar precisão de profundidade em `time.comp`) | Comparar `memory_bytes` e `over time`/`over space` com `spaces[0]` opcional e `guides` compactado |
| **4. Render Target Aliasing (`spaces[2]` ping-pong compartilhado)** | Alta | Reduz VRAM (~30–50 MB) sem custo GPU; `sun`/`near`/`bounced` sequenciais podem compartilhar o scratch `spaces[2]` se não sobrepostos | Médio (exige prova de lifetime/barreiras Vulkan) | Verificar com `VK_KHRONOS_VALIDATION_VALIDATE_SYNC=true` |
| **5. Redução de custo ALU/memória em `space.comp` (3x3 separável / `pow` por multiplicações / variância em `over time`)** | Alta | Alto (calcular variância uma vez em `over time` economiza 9 fetches/iteração; substituir `pow(x, 32.0)` por 5 multiplicações `x2=x*x...`) | Baixo (exato para `pow(..., 32)`) | Isolar apenas `pow(x, 32)` -> 5 muls e pré-cálculo de variância; validar `compare.py <= 1/255` |
| **6. Reduced Resolution Rendering / DRS** | Média | Já parcialmente usado (`1080p`/`720p`/`540p`); DRS ajudaria `light`/`add to the picture` (4K), menos eficaz enquanto `over space` for limitado por latência de barreira/cache | Médio (estabilidade temporal) | Testar somente após remover gargalo de cache/barreira em `over space` |
| **7. Temporal Reconstruction** | Média | Já existe `over time` + `temporalupscale`; aumentar acumulação temporal pode permitir `holes: 3 -> 2` | Médio (ghosting em objetos móveis — problema conhecido em `09-problemas-conhecidos.md`) | Testar `holes=2` em `near`/`bounced`/`mirrored` medindo erro visual em câmera em movimento |

> **Conclusão**: nenhum código do `PS5_VulkanTemplate` foi alterado. A menor medição discriminante no PS5 é comparar `holes = 1, 2, 3` e barreiras agrupadas entre `sun`/`near`/`bounced` para separar latência fixa por dispatch/barreira de custo de largura de banda no G-buffer 4K.
