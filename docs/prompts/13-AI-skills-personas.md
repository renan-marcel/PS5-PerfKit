## 13 · AI — skills-personas

**Dependências** TOOLS

**Perspectiva sugerida** ps5-architect

**Branch** feature/perf-skills-personas

### Implementação

Use o catálogo de 20 skills e 9 personas deste kit como fonte. Integre comandos reais descobertos em TOOLS aos exemplos de uso das skills, mantenha ambos os adaptadores e crie testes de seleção positiva e negativa. Respeite regras locais das CLIs.

### Critérios de aceitação

Materialize em projeto descartável. Valide frontmatter, TOML, nomes, seleção de uma skill e persona por CLI disponível. Simule entrada sem captura e exija plano de coleta em vez de diagnóstico inventado.

## Contrato comum do agente

Atue como engenheiro de performance de jogos. Implemente a etapa no checkout autorizado, teste e documente. Primeiro leia as instruções locais, git status, versões, CI e dependências. Procure recursos equivalentes antes de criar código. Não apague trabalho local. Os nomes do kit são propostas. Consulte os repositórios renan-marcel/PS5_PayloadSDK, PS5_Vulkan e PS5_VulkanTemplate como fontes de verdade para suas APIs. Preserve a camada de plataforma no SDK, primitivas de GPU no wrapper e integração gráfica no consumidor. Use um monorepo PS5-PerfKit para os módulos novos.

- Isole cada etapa em branch feature/perf-<tema>. Separe PRs por repositório e fixe revisões aprovadas ao integrar. Prepare diff, testes, riscos, rollback e descrição de PR. Publicação, merge ou implantação apenas sob autorização.
- No console preserve no_std, ABI, alinhamento, lifetime e recursos em voo. Mantenha funcionalidades opcionais e caminho sem coleta. Não confunda título com payload. Na ausência de extensões ou contadores marque indisponível. Não some CPU, GPU e waits sobrepostos.
- Use ferramentas reais encontradas no checkout. Faça formatação, lint, build, testes positivos, negativos e de falha. Quando pertinente valide sincronização Vulkan, imagens e retorno ao menu. No Template preserve critérios vigentes. Não mude referência para ocultar regressão.
- Compare com o mesmo equipamento, cena e configuração, alternando a ordem de builds e isolando uma mudança. Se houver ruído ou dados insuficientes, marque inconclusivo. Dados sintéticos validam a ferramenta, nunca o desempenho do console. Não invente resultados.
- Entregue arquivos modificados, comandos reproduzíveis, evidências, dependências e próxima etapa. Atualize progresso.csv no kit ou relatório de trabalho equivalente. Separe PC e PS5 e use pendente, bloqueado, falhou, aprovado ou não aplicável com motivo. Siga pelas tarefas independentes quando faltar hardware.
