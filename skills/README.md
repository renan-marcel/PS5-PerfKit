<!-- SPDX-License-Identifier: MIT -->
# PS5-PerfKit — Skills Locais (20 Especialidades)

Catálogo baseado em `docs/IA/fonte.json` e integrado aos comandos reais de `perfkit-cli` (`12-TOOLS`) via `tools/install_ai_adapters.py`.

## Materialização em projeto local (Codex e Claude)

```powershell
python tools/install_ai_adapters.py <pasta_do_projeto>
python tools/install_ai_adapters.py <pasta_do_projeto> --apply
```

- Nada é registrado globalmente; colisões com conteúdo divergente interrompem antes de qualquer gravação.
- Em entrada sem captura real, todas as skills exigem **plano mínimo de coleta** em vez de métricas inventadas.
- Licença das skills próprias: **MIT**.
