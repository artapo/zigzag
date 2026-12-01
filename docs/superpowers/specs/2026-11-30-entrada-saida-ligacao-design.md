# Entrada, saída e ligação pelo ponto mais próximo

Data: 2026-11-30. Abordagem escolhida: o próprio ZigZag calcula as ligações (A).

## Intenção

Quem digitaliza no Tajima DG15 escolhe onde cada peça começa e faz a peça
terminar no ponto mais próximo da peça seguinte. Assim o salto de linha entre
as duas fica curto, e a linha não precisa ser cortada e arrematada de novo. A
meta é que o agente do ZigZag, pelo MCP, consiga fazer o mesmo sem refazer o
desenho: sem fundir peças, sem quebrá-las, sem trocar o tipo de ponto e sem
transformar um texto em contornos.

Na sessão de 30/11/2026 (bordado `Elisa_GAIOLA_NOV-26`), o agente não
conseguiu. Ele calculou à mão os pontos mais próximos entre as flores e os
converteu na fração de 0 a 1 que `start`/`end` aceitam. Mesmo assim, as
flores em preenchimento não terminaram no ponto marcado, e a linha atravessou
flores já bordadas. O agente então passou as flores para satin, mudando a
aparência. No nome "Elisa", ele não tinha como ligar o E ao l: separou o texto
em peças por letra, o texto deixou de ser editável e surgiu uma fresta entre o
i e o s. Por fim, os caminhos manuais (`route_mm`) não giraram junto com o
desenho, e o primeiro PES girado saiu com fios longos atravessando o bordado.

## Como funciona hoje

- `Params::start` e `Params::end` (`src/params.rs:263`) guardam a entrada e a
  saída como fração do contorno, convertida em ponto por `outline_at`
  (`src/design.rs:958`).
- No planejamento (`plan`, `src/design.rs`, por volta das linhas 4000 a 5130),
  a saída só escolhe qual pedaço do último grupo, e em qual sentido, termina
  mais perto do ponto (`ender`, linha 4591). Em seguida, se o fim real estiver
  longe, o ZigZag costura uma linha reta até o ponto (linhas 4978 a 4987). Num
  preenchimento, essa linha passa por cima das fileiras prontas. O teste
  `start_and_end_points_place_the_first_and_last_stitch` só passa porque a
  saída fica no canto onde as fileiras já terminam.
- A entrada não tem esse defeito: o trecho até o primeiro ponto passa por
  baixo do que ainda vai ser bordado.
- `Params::join` (`Join::Jump` ou `Join::Run`) faz a linha seguir até o
  próximo objeto do mesmo bloco de cor, por qualquer distância, partindo de
  onde o objeto terminou e chegando ao início mais próximo do seguinte.
- Um texto é um único objeto. `Params::letters` guarda, por letra (índice do
  glifo), o que a linha faz depois dela: `Link::Trim`, `Link::Jump` ou
  `Link::Run`, codificado no id como `letters=0t+2j`. As letras não têm entrada
  nem saída próprias, e o planejador decide a ordem dos pedaços indo sempre ao
  mais próximo. O painel Sequence já mostra e edita essas ligações por letra.
- O agente não alcança `letters`: `add_text` e `edit_text` não têm o campo.
- `route_mm` (`Params::via`) guarda pontos absolutos, em mm a partir do centro
  do bastidor. `Document::transform` (`src/document/edit.rs:241`) não os
  transforma.

## Objetivos

1. Preenchimento (fill) e satin terminam de fato na saída, com tolerância.
2. Quando um objeto liga ao seguinte por salto ou corrido (`join`), a saída
   dele e a entrada do seguinte ficam nos pontos mais próximos entre os dois.
3. Um texto pode ligar suas letras automaticamente: se o vão entre duas
   letras seguidas for menor ou igual a um limite configurável, a linha salta
   (ou corre) entre os pontos mais próximos; se for maior, corta.
4. O agente controla tudo isso com poucos campos e enxerga as entradas, as
   saídas e as ligações do desenho.
5. `route_mm` acompanha as transformações do objeto.

## Fora do escopo

- Ligação automática entre todos os objetos do documento. Entre objetos, a
  ligação continua sendo pedida objeto por objeto, com `join`.
- Entrada e saída marcadas à mão em cada letra de um texto.
- Saída no meio de uma linha de ponto corrido (run) e nos demais tipos de
  ponto. Eles continuam terminando como hoje.
- Mudar o ângulo das fileiras para facilitar a saída.
- Ponto mais próximo depois de um corte: depois de cortar, a entrada continua
  sendo decidida pelo planejador.

## O que não pode acontecer

- A linha de ligação, ou o caminho até a saída, passar visível por cima de
  pontos já bordados.
- Obter a ligação trocando o tipo de ponto, fundindo peças ou quebrando-as.
- Um texto deixar de ser editável.
- Documentos que não usam `end`, `join` nem a ligação de letras mudarem de
  resultado.

## Restrições

- O repositório é um fork de `simpsoka/zigzag`, que lança versões com
  frequência. As mudanças devem ficar concentradas, para que trazer as
  atualizações não gere conflitos desnecessários, e devem seguir o estilo do
  projeto: comentários que explicam o porquê e testes no próprio arquivo.
- Todo parâmetro novo precisa sobreviver a salvar e reabrir, pelo id do
  elemento no SVG, como os demais em `Params::set`.
- O texto da interface passa por `tr()`/`trc()` e pelo fluxo de `po/README.md`.
  O que o agente lê (ferramentas MCP, descrições, resultados) fica em inglês e
  não é traduzido.
- Replanejar não pode ficar perceptivelmente mais lento num texto com muitas
  letras.
- A mudança entra no `CHANGELOG.md`.

## Abordagens consideradas

- **A. O ZigZag calcula as ligações (escolhida).** O planejador aplica uma
  regra só: ligar pelos pontos mais próximos, com salto até X mm, e cortar
  acima disso. Ela vale para objetos com `join` e para letras de um texto. Os
  pontos são recalculados a cada planejamento, então acompanham qualquer
  edição: mover uma letra, trocar o texto, girar o desenho. O agente só liga a
  opção, e a mesma opção serve a quem trabalha na tela. É a maior mudança no
  motor.
- **B. O agente calcula as ligações.** O motor só corrigiria a saída no
  preenchimento, e o agente ganharia ferramentas para medir pontos próximos e
  marcar entrada e saída em mm, inclusive por letra. O motor mudaria menos,
  mas o agente faria muitas chamadas e teria de refazer as contas a cada
  edição, que foi o tipo de ponto fixo que quebrou ao girar o desenho.
- **Descartada: ajustar os pontos depois do planejamento.** Mexer nos pontos
  já gerados brigaria com o caminho escondido e com os cortes que o
  planejador já decidiu.

O usuário escolheu A.

## Projeto

### 1. A saída é honrada no preenchimento e no satin

**Preenchimento.** A seção que contém a saída é dividida na fileira mais
próxima dela, e cada parte é bordada em direção à saída. A ordem é escolhida
para que todo deslocamento passe por baixo do que ainda vai ser bordado.
Exemplo, com fileiras horizontais, entrada no alto e saída no meio da lateral
direita: a linha desce escondida até o fim da parte de baixo, borda essa parte
de baixo para cima até a fileira da saída, sobe escondida por baixo da parte
de cima, ainda não bordada, e borda a parte de cima de cima para baixo,
terminando na fileira da saída. O planejador já sabe ordenar as seções de um
preenchimento para não passar sobre fileiras prontas e já sabe fazer o caminho
escondido (`route.rs`). A divisão deve reaproveitar esse mecanismo.

O usuário confirmou que, no DG15, entrada e saída do mesmo lado da peça dão
bom resultado; o mesmo princípio vale aqui.

**Satin.** Quando a saída cai no meio de uma coluna, a coluna é bordada em
duas partes que se encontram na saída, e o deslocamento entre elas passa
escondido por baixo da parte que falta. Era o que o agente fez à mão ao cortar
o "s" de "Elisa" em duas peças. Se a saída estiver dentro da tolerância de uma
das pontas da coluna, basta terminar nessa ponta, como hoje.

**Tolerância.** O usuário aceita que, numa peça pequena, a linha termine
levemente acima ou abaixo do ponto marcado. Conta como saída honrada o último
ponto que fica a até 1,5 mm do ponto pedido, o que cobre terminar na fileira
vizinha. Se nenhum plano chegar a essa distância, a peça termina onde as
fileiras (ou a coluna) chegarem mais perto, e o trecho reto até o ponto pedido
só é costurado se ficar escondido. Nunca por cima do que já foi bordado.

**Encontro das partes.** Onde as duas partes se encontram, não pode ficar
fresta nem fileira dobrada visível.

### 2. Ligação pelo ponto mais próximo entre objetos

Quando o objeto A tem `join` (`Jump` ou `Run`), o planejador calcula o par de
pontos mais próximos entre o contorno de A e o do objeto seguinte, B. Esse
seguinte é o mesmo que `join` já define: o próximo objeto no mesmo bloco de
cor. O ponto em A passa a ser a saída efetiva de A, honrada como na parte 1,
e o ponto em B passa a ser a entrada efetiva de B.

- `end` explícito em A e `start` explícito em B têm prioridade. Se só um dos
  dois estiver marcado, o outro ponto é o mais próximo dele.
- Sem `join` ("As Planned"), nada muda.
- Isso altera o resultado de documentos que já usam `join`, recurso que entrou
  na 0.1.15. A mudança é intencional, porque um salto longo nunca é o que se
  quer.

### 3. Ligação automática entre as letras de um texto

Dois parâmetros novos no objeto de texto, gravados no id como os demais:

- **Limite do vão** (mm). Vazio desliga a ligação automática.
- **Modo da ligação**: salto (padrão) ou corrido, com os mesmos significados
  de `Join::Jump` e `Join::Run`.

Todo texto criado a partir desta mudança, digitado na tela ou pelo agente,
já nasce com a ligação ligada: limite de 3 mm, modo salto. O usuário pediu
que a ligação pelo ponto mais próximo fosse o padrão dos textos. Os textos
que já estão em documentos salvos continuam desligados, para que um bordado
pronto não mude ao ser reaberto; quem quiser liga a opção no texto.

Com a ligação ligada:

- As letras são bordadas na ordem do texto, cada uma inteira antes da
  seguinte. Os espaços não contam como letras.
- Entre a letra k e a seguinte, o vão é a menor distância entre os contornos
  das duas. Se for menor ou igual ao limite, a linha liga pelo modo escolhido,
  saindo da letra k pelo ponto mais próximo da seguinte (honrado como na parte
  1) e entrando na seguinte pelo ponto mais próximo da letra k. Se o vão for
  maior, a linha corta.
- Uma ligação marcada na própria letra (`letters`) vence a automática: `Trim`
  corta mesmo com vão pequeno, e `Jump` ou `Run` ligam mesmo com vão grande,
  sempre pelos pontos mais próximos. Essa regra também vale quando a ligação
  automática está desligada: uma letra com `Jump` ou `Run` passa a sair pelo
  ponto mais próximo da seguinte.
- Uma letra com vários pedaços (o pingo do i, um acento) é bordada na ordem
  que o planejador escolher, mas o pedaço que contém a saída fica por último.
- A entrada da primeira letra segue `start` do texto, se houver. A passagem
  da última letra para o próximo objeto segue `join`/`trim` do texto, como
  hoje.
- Se, dentro do limite, existir um caminho escondido entre os dois pontos, ele
  é usado no lugar do salto, porque não deixa linha solta para cortar à mão.

### 4. O agente (MCP, `src/studio/tools.rs`)

- `set_object` ganha `start_mm` e `end_mm`: um ponto `[x, y]` em mm a partir
  do centro do bastidor, levado ao ponto mais próximo do contorno e gravado
  como `start`/`end`. `null` limpa. Os campos `start` e `end` atuais
  continuam.
- `add_text` e `edit_text` ganham o limite do vão em mm (`null` desliga), o
  modo (`"jump"` ou `"run"`) e as ligações por letra (índice do glifo e
  `trim`, `jump`, `run` ou `null`), que hoje só a interface alcança.
- `get_cuts` passa a listar também as ligações sem corte (salto, corrido e
  caminho escondido): de qual objeto (e de qual letra, num texto) para qual,
  ponto de saída, ponto de entrada, comprimento do vão e tipo. Para cada saída
  pedida, explícita ou calculada, informa a distância entre o ponto pedido e o
  ponto em que a peça de fato terminou.
- `get_design` informa, por objeto, a entrada e a saída em mm quando marcadas,
  e, nos textos, os parâmetros de ligação.
- As descrições das ferramentas e as instruções do agente no início de
  `tools.rs` passam a dizer que o ZigZag calcula os pontos mais próximos
  sozinho, para que o agente pare de fazer essa conta.

### 5. A tela

- No painel Stitch, as dicas de Jump e Run da linha Connect passam a dizer que
  a ligação sai do ponto mais próximo. Não há controle novo para objetos.
- Para um texto, o painel Stitch ganha uma linha de ligação das letras: modo
  (desligado, salto ou corrido) e o limite em mm.
- As linhas de letras no painel Sequence continuam mostrando as ligações. As
  decididas pela ligação automática aparecem em cinza, como as demais decisões
  do ZigZag.

### 6. `route_mm` acompanha as transformações

Ao transformar objetos (`Document::transform`), os pontos de `via` dos objetos
afetados recebem a mesma transformação. O construtor deve reproduzir o caso da
sessão (desenho girado antes de exportar o PES) e confirmar que ele fica
coberto.

## Como saber que funciona

- Preenchimento quadrado, fileiras horizontais, saída no meio da lateral
  direita: o último ponto fica a até 1,5 mm da saída, e nenhum deslocamento
  passa visível sobre fileiras prontas. O mesmo vale com entrada e saída do
  mesmo lado.
- Preenchimento pequeno, do tamanho de uma flor de 4 mm: honra a saída dentro
  da tolerância ou termina no mais perto possível, sem trecho visível.
- Coluna de satin com saída no meio: mesma verificação.
- Dois preenchimentos com `join=jump`: o salto mede o vão entre os pontos mais
  próximos, com a tolerância.
- Um texto com a ligação ligada: as letras saem na ordem do texto; vãos dentro
  do limite viram saltos curtos, e os maiores, cortes. Uma ligação marcada na
  letra vence a automática. O texto continua editável.
- Os parâmetros novos sobrevivem a salvar e reabrir.
- `route_mm` acompanha uma rotação.
- `set_object` com `end_mm` grava o ponto do contorno mais próximo. `get_cuts`
  lista as ligações e a distância entre a saída pedida e a real.
- Os testes existentes continuam passando. Os que mudam de resultado por
  causa da parte 2 (documentos com `join`) são atualizados com o novo valor
  esperado.

## Decisões deixadas ao construtor

- Como dividir a seção do preenchimento e a coluna do satin dentro do
  planejador, inclusive a sobreposição no encontro das partes.
- O algoritmo do par de pontos mais próximos e como mantê-lo rápido.
- Os códigos dos parâmetros novos no id, seguindo o estilo existente.
- Se os parâmetros novos usam `agent_set`, como `trim`, `stop` e `join`.
- A disposição dos controles na tela e o texto das dicas.

## Decisões tomadas por mim, a conferir

- Tolerância de 1,5 mm para a saída.
- `join` passa a ligar pelo ponto mais próximo também em documentos
  existentes.
- Ligação automática de letras ligada em textos novos, com limite de 3 mm e
  modo salto; textos já salvos continuam desligados.
- Com a ligação ligada, as letras são bordadas na ordem do texto.
- Caminho escondido, quando existe dentro do limite, vence o salto.
- Uma letra com `Jump` ou `Run` marcados sai pelo ponto mais próximo mesmo com
  a ligação automática desligada.
