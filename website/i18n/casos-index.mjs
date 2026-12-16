// Pagina-indice dos estudos de caso. Ordem: Quantum, 4 cadeias, multitaxa (acrescentar os proximos aqui).
// Resumos: 1-2 frases corridas; numero-chave so de valores ja conferidos nas paginas dos estudos.
export default {
  pt: {
    title: 'Estudos de caso',
    desc: 'Medidas feitas com o InscenityOS, contadas com a pergunta, o método, o que achamos e os limites: Quantum, 4 NAM + 4 IR em série e multitaxa.',
    lead: 'Cada estudo conta uma medida feita com o InscenityOS: a pergunta que ela responde, como foi feita, o que achamos e onde ela termina. Os números são atualizados quando chegam dados novos, e cada página guarda o seu histórico de atualizações.',
    upd: 'Atualizado em', go: 'Leia o estudo de caso',
    items: [
      { k: 'quantum', n: '@PROV_MS@', t: 'A ida e volta do áudio USB com a PreSonus Quantum ES 2, medida pelo InscenityOS e colocada ao lado dos valores que terceiros publicaram para a mesma interface. O valor mais baixo veio de um soak de 10 minutos; o valor reproduzido em várias rodadas foi @BEST_MS@.' },
      { k: 'taxa', n: '≈ 300 µs na cadeia vazia', t: 'Subir o USB de 48 para 96 kHz encurta o round trip? Em três boots, a cadeia vazia, sem nenhum processamento, ganhou cerca de 300 µs, e as cadeias com NAM e IR ganharam menos: o ganho está no transporte, e a qualidade sonora do processamento ainda não foi testada.' },
      { k: 'serie', n: '1,5 a 1,75 ms', t: 'Quatro redes neurais e quatro convoluções de IR, uma depois da outra e numa única thread, com o round trip entre 1,5 e 1,75 ms em três boots. O estudo mostra também quanto do prazo de cada bloco a cadeia consome, que o custo encosta no prazo e onde aparecem os blocos tardios.' },
      { k: 'multitaxa', n: '≈ 300 µs a menos na cadeia vazia', t: 'O que muda quando o transporte USB trabalha a 96 kHz e a cadeia de plugins continua a 48 kHz. Em três boots, a cadeia vazia ganhou cerca de 300 µs e as cadeias com NAM e IR ganharam menos: o ganho vem do transporte, e o atraso do reamostrador segue sem prova.' },
    ],
  },
  en: {
    title: 'Case studies',
    desc: 'Measurements made with InscenityOS, told with the question, the method, what we found and the limits: Quantum, 4 NAM + 4 IR in series and multirate.',
    lead: 'Each study tells the story of a measurement made with InscenityOS: the question it answers, how it was done, what we found and where it ends. The numbers are updated when new data arrives, and each page keeps its own update history.',
    upd: 'Updated on', go: 'Read the case study',
    items: [
      { k: 'quantum', n: '@PROV_MS@', t: 'The USB audio round trip with the PreSonus Quantum ES 2, measured by InscenityOS and placed next to the values third parties published for the same interface. The lowest value came from a 10-minute soak; the value reproduced over several runs was @BEST_MS@.' },
      { k: 'taxa', n: '≈ 300 µs on the empty chain', t: 'Does raising USB from 48 to 96 kHz shorten the round trip? Over three boots, the empty chain, with no processing at all, gained about 300 µs, and the chains with NAM and IR gained less: the gain is in the transport, and the sound quality of the processing has not been tested yet.' },
      { k: 'serie', n: '1.5 to 1.75 ms', t: 'Four neural networks and four IR convolutions, one after another in a single thread, with a round trip between 1.5 and 1.75 ms over three boots. The study also shows how much of each block\'s deadline the chain uses, that the cost touches the deadline and where the late blocks appear.' },
      { k: 'multitaxa', n: '≈ 300 µs lower on the empty chain', t: 'What changes when the USB transport works at 96 kHz and the plugin chain stays at 48 kHz. Over three boots, the empty chain gained about 300 µs and the chains with NAM and IR gained less: the gain comes from the transport, and the resampler delay is still unproven.' },
    ],
  },
};
