# Matriz e Política de Licenciamento — PS5-PerfKit

## 1. Estratégia modular

O `PS5-PerfKit` adota licenciamento modular para permitir reutilização ampla do núcleo independente sem violar as obrigações copyleft do ecossistema PS5 homebrew:

| Categoria | Licença SPDX | Escopo no repositório | Restrições |
|---|---|---|---|
| **Núcleo independente** | `MIT OR Apache-2.0` | `crates/perfkit-core`, `crates/perfkit-clock`, `crates/perfkit-protocol`, `crates/perfkit-ffi`, `crates/perfkit-analysis`, `crates/perfkit-benchmark`, `adapters/host`, `tools/perfkit-cli`, `desktop/PerfKit.Studio` | Proibido copiar código GPL ou depender (direta ou transitivamente) de crates GPL/AGPL/LGPL |
| **Skills e personas próprias** | `MIT` | `agents/`, `skills/` | Somente documentação/instruções próprias do projeto |
| **Adaptadores de ecossistema GPL** | `GPL-3.0-or-later` | `adapters/ps5-platform` (e futuros `adapters/ps5-vulkan`) | Podem linkar/adaptar `PS5_PayloadSDK` ou `PS5_Vulkan`; nunca importados por crates permissivas |
| **Testes de consumidor C/C++** | `MIT OR Apache-2.0` | `tests/ffi-c/` | Testam exclusivamente a ABI permissiva `perfkit-ffi` |

## 2. Obrigações para distribuições combinadas

1. **Distribuição apenas do núcleo / host / Studio**: licenciada sob `MIT OR Apache-2.0` (sem dependência GPL); redistribuir `LICENSE-MIT`, `LICENSE-APACHE` e `THIRD_PARTY_NOTICES.md`.
2. **Distribuição combinada (título/payload PS5 linkando `libps5platform.a` ou `ps5-vulkan`)**: o binário combinado é regido por **GPL-3.0-or-later** (`LICENSE-GPL-3.0`), compatível com `MIT` e `Apache-2.0` (Apache-2.0 é compatível unidirecionalmente com GPLv3). A distribuição deve incluir `LICENSE-GPL-3.0`, código-fonte correspondente e atribuições em `THIRD_PARTY_NOTICES.md`.
3. **Sem contaminação reversa**: nenhum arquivo ou código derivado de repositórios GPL pode ser copiado para `crates/`, `adapters/host/`, `tools/` ou `desktop/`.

## 3. Verificação automatizada

Execute na raiz do repositório:

```powershell
python tools/check_licenses.py
```

O verificador valida automaticamente:
- Presença de `LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE-GPL-3.0` e `THIRD_PARTY_NOTICES.md`.
- Campo `license` explícito em todos os `Cargo.toml` de membro do workspace, conferindo conformidade com a política por diretório (`crates/`, `adapters/host`, `tools/` -> `MIT OR Apache-2.0`; `adapters/ps5-*` -> `GPL-3.0-or-later`).
- Cabeçalho `SPDX-License-Identifier` em todos os arquivos-fonte (`.rs`, `.c`, `.cpp`, `.h`, `.cs`, `.py`) do código do toolkit.
- Grafo de dependências (`cargo metadata`) garantindo que **nenhuma crate permissiva dependa direta ou transitivamente de qualquer pacote GPL/LGPL/AGPL** (incluindo adaptadores `adapters/ps5-*`).
- Auditoria de licenças de todas as dependências externas listadas no `cargo metadata`.
