# Ícones e layout do FIFINE AmpliGame D6

Estes arquivos são **dados gerados**, não código:

- `p<perfil>g<página>k<tecla>.jpg`: um JPEG 100x100 (qualidade 90, já girado 180 graus) por tecla.
- `layout.rs`: perfis, páginas e teclas (rótulo, tipo de ação e valor) apontando para os JPEGs.
  É incluído por `user/src/bin/deck.rs`.

Foram exportados uma única vez a partir do layout atual do usuário
(`C:\tmp\d6\d6-layout.json`), chamando `render_key()` do `d6.py` daquele projeto,
que é quem desenha os emojis (fonte Segoe UI Emoji). Nada neste repositório
depende de Python em tempo de execução.

**Sem acentos:** na exportação, os textos (nome do perfil, das páginas, rótulo e valor das
teclas) passam por `unicodedata.normalize('NFD')` removendo as marcas combinantes
("Início" vira "Inicio", "Câmera" vira "Camera"). Os emojis ficam como estão. O arquivo
original do estúdio mantém os acentos.

Para atualizar o layout: edite no estúdio do projeto `d6`, depois refaça a exportação
(o roteiro é: para cada perfil/página/tecla, gravar `d6.render_key(tecla)` em
`p<P>g<G>k<K>.jpg` e regenerar `layout.rs` com a mesma estrutura do arquivo atual).
