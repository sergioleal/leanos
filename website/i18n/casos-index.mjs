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
      { k: 'serie', n: '1,5 a 1,6 ms', t: 'Quatro redes neurais e quatro convoluções de IR, uma depois da outra e numa única thread, com o round trip na faixa de 1,5 a 1,6 ms. O estudo mostra também quanto do prazo de cada bloco a cadeia consome e onde aparecem os blocos tardios.' },
      { k: 'multitaxa', n: '154 a 306 µs a menos', t: 'O que muda quando o transporte USB trabalha a 96 kHz e a cadeia de plugins continua a 48 kHz. Nas seis cadeias medidas o round trip diminuiu, a um custo de menos de 1 µs por bloco, e a cadeia vazia mostrou por que ainda são necessários mais boots.' },
    ],
  },
  en: {
    title: 'Case studies',
    desc: 'Measurements made with InscenityOS, told with the question, the method, what we found and the limits: Quantum, 4 NAM + 4 IR in series and multirate.',
    lead: 'Each study tells the story of a measurement made with InscenityOS: the question it answers, how it was done, what we found and where it ends. The numbers are updated when new data arrives, and each page keeps its own update history.',
    upd: 'Updated on', go: 'Read the case study',
    items: [
      { k: 'quantum', n: '@PROV_MS@', t: 'The USB audio round trip with the PreSonus Quantum ES 2, measured by InscenityOS and placed next to the values third parties published for the same interface. The lowest value came from a 10-minute soak; the value reproduced over several runs was @BEST_MS@.' },
      { k: 'serie', n: '1.5 to 1.6 ms', t: 'Four neural networks and four IR convolutions, one after another in a single thread, with a round trip in the 1.5 to 1.6 ms range. The study also shows how much of each block\'s deadline the chain uses and where the late blocks appear.' },
      { k: 'multitaxa', n: '154 to 306 µs lower', t: 'What changes when the USB transport works at 96 kHz and the plugin chain stays at 48 kHz. In the six chains measured the round trip went down, at a cost of under 1 µs per block, and the empty chain showed why more boots are still needed.' },
    ],
  },
};
