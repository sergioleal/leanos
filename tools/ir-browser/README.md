# ir-browser

Navegador local das IRs pessoais: tabela ordenável/filtrável (taxa, canais, bits, faixa de duração, pacote, texto),
pré-escuta e forma de onda no navegador, favoritas e exportação da lista de nomes. **Somente leitura**, só `127.0.0.1`,
sem internet, só biblioteca padrão do Python. Lê também dentro de `.zip` (em memória, nada é extraído).

```powershell
.\tools\ir-browser\start.ps1 -Lib "C:\caminho\para\Fonts\ir"      # abre http://127.0.0.1:8770/
```

- Primeira execução indexa (alguns minutos para ~22 mil IRs); o índice vai para `out\ir_index.json` (fora do git). Botão **Reindexar** refaz.
- Clique numa linha: desenha a forma de onda; **▶ Tocar** (ou duplo clique) toca. ★ marca favorita (guardada no navegador); **Exportar favoritas** baixa um `.txt` com nomes/caminhos, sem áudio.
- Regra do projeto: nenhuma IR nem o índice vão para o repositório.
