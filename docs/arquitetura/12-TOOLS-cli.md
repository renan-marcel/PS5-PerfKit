# 12 · TOOLS — CLI Host e Exportação de Relatórios (`perfkit-cli`)

## 1. Comandos reais descobertos

```powershell
cargo run --release -p perfkit-cli -- --help
cargo run --release -p perfkit-cli -- import <pasta> --out <catalogo.json> [--hint fat|slim|pro]
cargo run --release -p perfkit-cli -- summary <entrada.json> --format <json|csv|html|perfetto> [--target-fps 60] [--out <arquivo>]
cargo run --release -p perfkit-cli -- compare <baseline.json> <candidata.json> [--format json|html] [--out <arquivo>]
cargo run --release -p perfkit-cli -- marco1-reports <pasta_saida>
```

## 2. Códigos de saída documentados

| Código | Significado |
|---|---|
| `0` | Sucesso (ou comparação `IMPROVED` / `STABLE`) |
| `1` | Erro de uso, argumentos inválidos ou I/O |
| `2` | Falha de validação de esquema, integridade JSON ou paridade CSV |
| `3` | Comparação A/B com veredito `REGRESSED` |
| `4` | Comparação A/B com veredito `INCONCLUSIVE` ou `INCOMPATIBLE` |

## 3. Garantias de segurança e compatibilidade

- **HTML 100% offline e escapado**: escapa `&`, `<`, `>`, `"` e `'` em todos os campos de dados; zero scripts externos; UTF-8 reproduzível byte a byte.
- **CSV protegido contra fórmulas**: células iniciadas por `=`, `+`, `-`, `@`, `\t` ou `\r` recebem prefixo `'` antes da codificação RFC-4180.
- **Perfetto JSON (`traceEvents`)**: exporta formato Chrome Trace Event compatível com `ui.perfetto.dev` mantendo **CPU (`pid=1`) e GPU (`pid=2`) em trilhas separadas** com `otherData.cpu_gpu_calibrated = false`. Nota de integridade: a estrutura JSON e eventos foram validados por testes automatizados locais; a abertura visual interativa no navegador em `ui.perfetto.dev` não foi executada neste host CLI sem interface gráfica.
