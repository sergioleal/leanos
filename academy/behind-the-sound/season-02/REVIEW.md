# Revisão da Temporada 2

**Atualização:** 2026-12-08. **Escopo autorizado:** nove artigos BTS-011 a BTS-019, do plano v0.2. **Branch:** codex/academy-revisao-didatica. A etapa começou em 7030e84; durante a redação, e33b67d registrou a publicação da Temporada 1 e c3249d9 preservou os quatro primeiros rascunhos desta temporada. Esses commits foram mantidos. A comparação das fontes anteriores usa e33b67d.

## Entrega

Nove artigos completos v0.1, nove fichas, índice de leitura e manifesto. Cada artigo tem um diagrama Mermaid; são nove diagramas e 33 entradas bibliográficas citadas, com reutilização de documentos. A Academy passa a 31 artigos, 34 diagramas e 129 entradas nas três temporadas. Permanecem planejadas 45 pautas das Temporadas 3–6.

Todos os documentos desta etapa estão em academy/. Não houve produção audiovisual, experimento, medição de interface, simulação de protocolo ou alteração do código do site.

## Revisão do texto inteiro

Os artigos foram relidos para verificar se os nomes chegam acompanhados de uma explicação que o músico consiga acompanhar. As situações variam: tocar com efeitos, conectar uma interface sem instalação adicional, receber dados numa placa interna, expandir entradas e levar canais entre palco e mesa. Não se aplicou analogia obrigatória ou a mesma abertura a todos os episódios. O aprofundamento é opcional e não substitui relações necessárias ao corpo.

| Artigo | Relação desenvolvida | Condição preservada |
| --- | --- | --- |
| BTS-011 | A execução contínua é atendida por grupos de dados; o endpoint distingue caminhos e sentidos. | Microquadro não é latência total; período de serviço depende da configuração. |
| BTS-012 | O dispositivo descreve capacidades para um driver conhecido; um exemplo de seleção de clock torna a descrição concreta. | Classe, velocidade, conector e suporte do sistema são informações distintas. |
| BTS-013 | O protocolo atravessa controladores e chega à memória; o driver prepara as transferências. | DMA não elimina CPU e não é exclusivo desse transporte; dock não transforma USB em PCIe. |
| BTS-014 | Escrever numa região, avisar e processar são trabalhos coordenados. Lanes carregam dados reunidos, não um microfone cada. | Transação, notificação e execução têm tempos e responsabilidades diferentes. |
| BTS-015 | O receptor reúne bits usando duas referências; 24 bits úteis podem ocupar uma posição de 32 bits. | I²S básico tem três sinais; MCLK depende do componente e o encaixe externo não é universal. |
| BTS-016 | A porta óptica pode receber outro formato; a taxa maior pode usar posições antes destinadas a canais distintos. | Canais, S/MUX, modo e clock exigem suporte nas duas pontas. |
| BTS-017 | Pacotes podem chegar com intervalos irregulares enquanto a reprodução segue uma referência compatível. | Buffer dá margem limitada; Dante, AES67 e AVB não têm o mesmo papel nem interoperabilidade automática. |
| BTS-018 | Tecnologias podem ocupar trechos diferentes do mesmo caminho; a comparação começa pelos pontos observados. | Nenhum ranking de latência por nome do barramento; residual não identifica sozinho sua causa. |
| BTS-019 | A transmissão pode ficar dez vezes mais curta e alterar pouco um percurso dominado por esperas. | Mais capacidade pode ajudar em congestionamento; o exemplo calculado não mede um protocolo real. |

Na segunda leitura foram desenvolvidas as fontes de clock de UAC 2.0 com uma escolha concreta da interface, reexplicada a relação entre lanes e canais e removidos anúncios e comentários de produção do corpo. I²S passou a ser situado pelo percurso entre chips e computador. As contas mantêm suas hipóteses próximas dos valores.

Foram considerados acesso, clareza, motivação musical, mecanismo, função dos visuais, progressão, rigor, consequência prática, fontes e independência editorial. Não se criaram notas de melhoria para textos antes inexistentes. A revisão autoral não equivale a teste com leitores, gravação de leitura em voz alta, parecer independente ou aprovação individual do usuário. Contagem de links e referências verifica integridade, não demonstra aprendizagem.

## Fontes e limites de consulta

As bibliografias de cada artigo ligam afirmações a documentos primários. USB usa a especificação 2.0, os trechos pertinentes de UAC 1.0 e 2.0 e documentação de endpoints do sistema. O recorte de classe 1.0/2.0/3.0 preserva a pauta original e não declara 3.0 como revisão mais recente. Para as funções básicas de 3.0, foi acessível a prévia pública IEC 62680-1-6:2019; não se alegou leitura integral da norma.

Thunderbolt e PCIe usam documentos de arquitetura, DMA, MSI e acesso à memória. O brief histórico da Intel e WP350 da AMD/Xilinx documentam mecanismos, sem transportar números de gerações antigas para um ranking atual de áudio. A especificação I²S da NXP e o datasheet do PCM1808 separam o formato básico dos requisitos de um conversor concreto.

Os manuais RME exemplificam modos e canais de formatos dedicados, sem adotar publicidade de qualidade. Os canais por ligação ADAT foram derivados das quatro portas descritas. Documentação da Audinate distingue fluxos nativos, RTP e parâmetros de sincronização; Avnu documenta requisitos e certificação de redes. AES67 é explicado com a apresentação pública da AES: a prévia da norma não ficou acessível. Um white paper antigo de AVB também não ficou acessível e não foi usado como referência consultada.

Não se declarou leitura integral de todas as especificações ou validade universal de uma implementação. Datas e condições de consulta estão nos textos. Documentos de fabricantes sustentam exemplos técnicos, sem recomendação de compra.

## Cálculos e recortes

Os exemplos foram conferidos por suas unidades e operações. Serviço a cada 125 µs e 48 kHz dá seis quadros de áudio; estéreo com três ou quatro bytes por amostra dá 36 ou 48 bytes. A 44,1 kHz, a média de 5,5125 exige distribuição inteira ao longo do tempo, não meia amostra transmitida.

Em I²S estéreo, 48 kHz com posições de 32 bits dá BCLK de 3,072 MHz; com 24, 2,304 MHz, se a configuração for suportada. Em rede, 64 canais de 24 bits a 48 kHz dão 73,728 Mbit/s de amostras numa direção; posições de 32 bits dão 98,304 Mbit/s. Cabeçalhos e outros custos não estão nesses valores.

Em BTS-019, oito canais com 48 quadros e três bytes por amostra formam 1.152 bytes, ou 9.216 bits. A transmissão hipotética a 100 Mbit/s leva 92,16 µs; a 1 Gbit/s, 9,216 µs. Somando a espera de 0,5 ms e outras etapas consecutivas de 2 ms, o recorte fica em 2,592160 ou 2,509216 ms. O início já tem o grupo pronto; formação, cabeçalhos, disputa e ida e volta não foram implicitamente acrescentados. N/fs de 128/48000 dá aproximadamente 2,67 ms e não mede a latência completa.

## Integração

O gerador atual contém Temporadas 0 e 1, não season-02. O handoff pede acrescentar a terceira temporada, preservar rotas e versões anteriores e atualizar a continuidade de BTS-010 junto com as páginas novas. Os corpos públicos das temporadas anteriores permanecem iguais à base e33b67d. A mudança de A12 para BTS-001 já pertence à integração anterior.

O conversor Markdown e o parser de diagramas existentes são usados em memória para verificar compatibilidade. O mapa de destinos inclui as três temporadas apenas no verificador; isso não altera site-build, não escreve em out/ e não equivale a deploy ou inspeção de navegador.

## Resultado das verificações

- 87 documentos Markdown conferidos quanto a controles indevidos e caracteres de substituição. Conferência final: 901 links e âncoras locais válidos, incluindo os relatórios cumulativos.
- Nove artigos e nove fichas com títulos, perguntas, IDs e versão 0.1 consistentes. As 33 entradas novas são citadas no corpo, com numeração contínua e destinos válidos.
- Os 31 artigos foram convertidos em memória pelo articleToHtml existente: 34 SVG, 129 referências e 210 âncoras HTML válidas. Os nove diagramas novos e os 25 anteriores foram aceitos pelo parser real e verificados como acíclicos.
- Nenhum comentário interno, ficha ou link .md vazou para o HTML verificado. As rotas da Temporada 2 foram fornecidas apenas ao verificador; o gerador de produção continua dependendo da integração indicada no handoff.
- Cálculos de quadros, bytes, relógios I²S, dados de rede, serialização e duração N/fs conferidos. São exemplos calculados sob as condições registradas, sem benchmark ou áudio gerado.
- Os 76 IDs, títulos e abordagens do catálogo permanecem iguais à base. O plano original e os 22 corpos das temporadas anteriores permanecem idênticos byte a byte a e33b67d.
- Todos os arquivos desta entrega são Markdown em academy/. Não houve escrita em website/, out/ ou diretórios vizinhos; nenhuma mudança do gerador ou inspeção visual em navegador.

## Publicação e entrega

Publicação direta permanentemente autorizada, sem prévia ou nova confirmação. O manifesto organiza os caminhos completos para a integração pelo site. Registrar versão, URL e data somente após publicação verificada. Manter arquivos e branch locais; concluir a etapa editorial com commit e push.
