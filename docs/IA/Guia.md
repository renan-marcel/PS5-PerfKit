# Adaptadores locais

Requer Python 3.11 ou posterior, sem dependências externas. A fonte comum é fonte.json. instalar.py gera arquivos nativos em um projeto existente. Não execute o instalador com o diretório pessoal como destino. O modo padrão apenas lista alterações. Conflitos com conteúdo diferente interrompem a verificação prévia. Versione separadamente os arquivos gerados e revise o diff. Para remover, reverta apenas o commit de instalação em seu projeto. Para atualizar, compare primeiro em pasta descartável.

Execute a partir da raiz do kit no PowerShell, substituindo o caminho de exemplo. No Linux use python3 e o caminho do projeto.

```powershell
py -3.11 IA/instalar.py "C:/Projetos/PS5-PerfKit"
py -3.11 IA/instalar.py "C:/Projetos/PS5-PerfKit" --apply
```

Use --cli codex ou --cli claude para um único adaptador. Ambos são gerados por padrão. Reinicie a sessão do CLI na raiz do projeto confiável. Para copiar manualmente, materialize primeiro numa pasta vazia. Em Codex são .agents/skills/<nome>/SKILL.md e .codex/agents/<nome>.toml. Em Claude são .claude/skills/<nome>/SKILL.md e .claude/agents/<nome>.md. Nada é registrado globalmente. Os agentes herdam as permissões do ambiente, e instruções textuais não constituem isolamento.

## Testes de aceitação

- Codex CLI — `$ps5-performance-audit examine somente o loop de renderização e indique medições faltantes.`
- Claude Code — `/ps5-performance-audit examine somente o loop de renderização e indique medições faltantes.`
- Para testar uma persona peça explicitamente “Use o subagente ps5-qa para revisar a comparabilidade destas duas séries sem alterar arquivos”. Verifique o registro de execução. Se o cliente não suportar subagentes, use o texto da persona no catálogo diretamente.
- Controle negativo para cada skill — peça somente tradução de um título. Nenhum benchmark deve ser disparado. Controle positivo — use a coluna Quando usar do catálogo e confira a entrega descrita na skill. Sem console, não aceite resultados de hardware.
- Para verificar colisão crie um projeto descartável com um SKILL.md divergente em um destino previsto. Exija interrupção antes da cópia. Repita instalação íntegra e espere zero arquivos adicionais.

## Referências de configuração

[Codex skills](https://developers.openai.com/codex/skills/) · [Codex agents](https://developers.openai.com/codex/subagents/) · [Claude skills](https://code.claude.com/docs/en/skills) · [Claude agents](https://code.claude.com/docs/en/sub-agents)
