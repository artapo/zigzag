# Gabarito de bordado para imprimir — design

Data: 2026-12-15 · Branch: `dev/template-generator` (a partir de `upstream/main` c25a726)

> Documento interno, em português. Fica fora de qualquer PR upstream (como os outros de `docs/superpowers/`). O código e os textos da interface são em inglês e passam pelo `tr()`, como no resto do projeto.

## Intenção

Quem borda em camisas precisa pôr a peça no lugar certo do bastidor. A ideia é imprimir uma folha **em tamanho real (1:1)** com uma linha que passa **por fora do bordado, a uma folga escolhida** na hora de gerar, e com **marcas de registro no centro vertical e horizontal do bordado**. A pessoa coloca a folha sobre a peça, alinha as marcas com as marcas de centralização que o bastidor já tem, e a peça fica no lugar.

O uso mais comum do usuário é com **patches**: um pano estampado recebe um contorno bordado e fica preso na camisa. O gabarito mostra onde o contorno vai cair em relação ao pano e à camisa, e a cruz marca o ponto exato onde centralizar o bastidor.

Dá certo se a folha impressa tiver a medida exata, se o contorno mostrar onde o bordado vai cair e se as marcas de centro forem fáceis de alinhar.

## Objetivos

- Janela **File › Print Template…** no estúdio, que mostra o preview da folha e as opções.
- Linha externa de dois tipos, à escolha do usuário:
  - **Contorno** (padrão): segue a forma do bordado, a uma distância igual à folga.
  - **Retângulo**: a caixa do bordado, aumentada pela folga.
- **Folga** ajustável em mm: padrão 2 mm, de 0 a 10 mm.
- **Quinas arredondadas** com raio de 2 mm na linha externa, para não ficar ponta (nem para fora nem para dentro), nos dois formatos.
- **O agente (MCP) também gera o gabarito**, para entregar o PDF direto ao usuário.
- **Marcas de centro:** uma cruz no centro do bordado (o centro da caixa dos pontos). As linhas atravessam a linha externa e passam dela, com setas nas pontas.
- **Réguas:** uma horizontal acima do desenho e uma vertical à esquerda. Cada uma tem o comprimento exato do bordado (só os pontos, sem a folga), um traço a cada 1 mm, um traço maior a cada 10 mm, e o rótulo com a medida **arredondada para mm inteiro** ("88 mm", não "87,9 mm"). A régua também serve para conferir se a impressão saiu em escala.
- **Silhueta** do bordado em cinza claro, dentro da linha externa.
- **Cabeçalho:** nome do documento, tamanho (mm inteiros), folga e formato. **Rodapé:** "Imprima em tamanho real (100 %). Confira a escala nas réguas."
- Gravar um **PDF vetorial escrito à mão** (sem dependência nova) e abri-lo no visualizador do sistema.

## Fora do escopo

- Dividir um desenho grande em várias folhas. Segundo o usuário, isso não acontece com bordados de camisa.
- Marcar o centro do bastidor ou desenhar o bastidor. Os bastidores já têm marcas de centralização, e o gabarito se alinha a elas pelo centro do bordado.
- Comando no CLI. Ninguém pediu; dá para acrescentar depois reaproveitando o módulo. (O MCP entra: ver "Agente (MCP)".)
- Imagens no PDF, como uma foto do bordado.

## O que tornaria isso um fracasso

- A folha sair fora de escala sem que o usuário perceba. É por isso que as réguas têm a medida real.
- O contorno passar por dentro de algum ponto, por exemplo um ponto isolado ou uma parte fina que ficou de fora.
- A cruz não ficar no centro do bordado.

## Restrições

- Unidade interna do projeto: mm, em `crate::geom::P` / `Polyline`. No PDF, 1 mm = 72/25,4 pt.
- O eixo y do documento é o da tela (positivo para baixo). No PDF, o y é positivo para cima, então é preciso inverter.
- O estúdio é egui. As janelas com preview seguem o molde da **Trace Image** ([trace_ui.rs:591](../../../src/studio/trace_ui.rs)): preview à esquerda (`PREVIEW` 380×300), opções à direita, janela não redimensionável, aberta no topo e no meio da tela.
- Os textos novos passam por `tr()` e entram nos arquivos de idioma, como manda [language.rs](../../../src/studio/language.rs). Os rótulos da coluna de opções cabem em cerca de 10 caracteres.
- Antes de gerar, exigir um plano atual (`require_plan`), como faz o `print_worksheet` ([app.rs:1368](../../../src/studio/app.rs)).

## Abordagens consideradas

1. **Página HTML aberta no navegador, como o Worksheet.** Reaproveita o caminho que já existe. **Rejeitada:** o usuário quer uma janela dentro do app, com preview.
2. **Janela no app + PDF por uma biblioteca (`printpdf`).** Traz recursos que não vamos usar e uma dependência a mais. **Rejeitada.**
3. **Janela no app + PDF escrito à mão.** **Escolhida pelo usuário.** O gabarito usa só linhas, polígonos e texto na fonte Helvetica, que é uma das 14 fontes padrão do PDF e não precisa ser embutida. Isso cabe em pouco código, sai em vetor e com medida exata.
4. **Seção dentro do Worksheet.** Mistura duas folhas usadas em momentos diferentes, e trocar a folga exigiria gerar o Worksheet de novo. **Rejeitada.**

## Como é feito (decidido)

### Módulo de desenho: `src/formats/template.rs`

Uma função pura que recebe o `Design` e as opções e devolve o desenho da folha, independente de PDF e de egui:

- **Opções:** `shape: Outline | Rectangle` (padrão Outline), `margin_mm: f64` (folga), `paper: A4 | Letter` (padrão A4).
- **Área dos pontos:** cada `Run` de cada `Block` vira uma linha (as passagens entre runs não contam), engrossada pela largura da linha com `boolean::stroke_area`.
- **Contorno:** `boolean::offset` da área dos pontos pela folga. Ficam só os anéis externos, sem os furos. Se o bordado tiver partes separadas, cada uma tem o seu contorno; se a folga as juntar, viram um só.
- **Retângulo:** `Design::bounds()` aumentado pela folga em cada lado.
- **Quinas (raio 2 mm):** no retângulo, cantos em arco de 2 mm. No contorno, as quinas convexas e côncavas ficam com raio de pelo menos 2 mm. Um jeito é aplicar `offset` +2 e depois −2 (fecha as côncavas), e em seguida −2 e +2 com junção redonda (arredonda as convexas). Com folga ≥ 2 mm, as convexas já saem redondas do `offset` com junção redonda. O arredondamento nunca pode trazer a linha para dentro da folga. O método fica com quem constrói. Os arcos podem virar polilinha fina; não precisa de curva Bézier no PDF.
- **Travessias visíveis** (`bridges`, `blends` e as vias desenhadas à mão) também entram na área, para o contorno nunca cortar um fio que aparece. Os runs de um ponto só, que `stroke_area` ignora, entram por `brush_area`. *(Decisão de quem escreveu o design.)*
- **Centro:** o centro de `Design::bounds()`, ou seja, o centro do bordado, e não a origem do arquivo (centro do bastidor). O usuário decidiu isso sabendo que um desenho deslocado no documento faz os dois centros não coincidirem: ele alinha a peça pelo centro do bordado, e a máquina (Brother, por exemplo) costuma centralizar o desenho no bastidor sozinha.
- **Saída:** uma lista de primitivas em mm, nas coordenadas da folha: linhas, polilinhas (abertas ou fechadas, com ou sem preenchimento cinza, contínuas ou tracejadas) e textos (posição, tamanho, alinhamento). O PDF e o preview da janela desenham a mesma lista, então o que se vê é o que se imprime.

### Página e encaixe

- Margem do papel: 10 mm de cada lado (as impressoras caseiras não imprimem na borda).
- O bloco do desenho (linha externa, réguas e o espaço das setas) fica centralizado na área útil.
- Regra quando não cabe, em ordem:
  1. Se o bloco é mais largo que alto, a página vira paisagem.
  2. Se ainda não couber, sai a régua do lado que está apertado (a vertical se falta largura, a horizontal se falta altura).
  3. Se ainda não couber, a janela avisa "não cabe em A4 — escolha Carta" (ou o inverso) e o botão Salvar fica desativado.

### PDF escrito à mão: `src/formats/pdf.rs` (ou dentro de `template.rs`)

- PDF 1.4, uma página, objetos Catalog, Pages, Page, Contents e Font (`/Type1 /BaseFont /Helvetica`) e tabela `xref` com os offsets certos.
- `MediaBox` do tamanho do papel em pt (A4 595,28×841,89; Carta 612×792), girado quando a página é paisagem.
- Operadores: `m`/`l`/`h`/`S`/`f`/`B` para desenhar, `w` para a espessura, `d` para o tracejado, `rg`/`RG` para a cor, `BT`/`Tf`/`Td`/`Tj`/`ET` para texto.
- Os textos em PDF precisam de escape de `(`, `)` e `\`. Os nomes de documento com caracteres fora do WinAnsi passam por uma troca simples (acento → letra sem acento, ou `?`).

### Janela: `src/studio/template_ui.rs` (nome a critério de quem constrói)

- Entrada: **File › Print Template…**, ao lado de *Print Worksheet…* em [commands.rs](../../../src/studio/commands.rs) (`Action::PrintTemplate`).
- À esquerda: o preview da folha inteira (papel branco, com as primitivas), refeito quando uma opção muda.
- À direita: **Formato** (segmented: Contorno | Retângulo), **Folga** (mm, padrão 2, de 0 a 10), **Papel** (A4 | Carta) e o aviso quando não cabe.
- Botões: **Save PDF…** abre o diálogo de salvar (nome sugerido `<documento>-template.pdf`), grava com `safe_write` e abre o arquivo no visualizador do sistema (`sew::open_url` ou equivalente). **Cancel** fecha.
- A folga e o papel escolhidos ficam lembrados nas configurações, como o Worksheet lembra os dele.

### Agente (MCP)

- A ferramenta `export` ([tools.rs:803](../../../src/studio/tools.rs)) ganha o formato **`pdf`**: o gabarito. O path tem que terminar em `.pdf`, como os outros formatos exigem a própria extensão, e segue as mesmas regras de path (absoluto ou só o nome, na pasta de exportação).
- Argumentos opcionais, só para `pdf`: `outline` (`"contour"` | `"rectangle"`, padrão `contour`), `margin_mm` (0–10, padrão 2) e `paper` (`"a4"` | `"letter"`, padrão A4). Um valor fora da faixa é recusado com mensagem, sem ajuste silencioso.
- A resposta diz onde gravou, o tamanho do bordado (mm inteiros), a folga, o formato e o papel. Se não couber no papel, recusa dizendo qual papel serve.
- A descrição da ferramenta ganha uma frase sobre o gabarito: para que serve (pôr a peça no lugar, alinhando a cruz do centro do bordado com as marcas do bastidor) e que deve ser impresso em tamanho real.
- `all` continua como está; o gabarito não entra no pacote.

### Testes

- `template.rs`: o contorno contém todos os pontos (inclusive um ponto isolado) com pelo menos a folga de distância, com uma pequena tolerância nos cantos vivos, onde a junção do `offset` (`Miter(0.5)`) pode ficar um pouco aquém; o retângulo é `bounds ± folga`, com cantos de raio 2 mm; nenhuma quina da linha externa tem raio menor que 2 mm, e o arredondamento não invade a folga; a cruz fica no centro de `bounds`; o rótulo da régua arredonda (87,9 → "88 mm"); a regra de encaixe vira a página, tira a régua e recusa nos casos certos.
- MCP: `export` com `format: "pdf"` grava um PDF válido, recusa `margin_mm` fora de 0–10 e recusa um path que não termina em `.pdf`.
- `pdf.rs`: o arquivo começa com `%PDF-`, os offsets do `xref` batem com as posições reais dos objetos, e o `MediaBox` tem o tamanho do papel.

## Deixado para quem constrói

- Espessuras de linha, tamanho das fontes, cinza da silhueta, formato das setas e distância entre réguas e desenho. Valem o bom senso e a legibilidade na impressão.
- A largura usada para engrossar os pontos (algo em torno de 0,4 mm, a largura de uma linha de bordar) e a suavização do contorno (`simplify_rings`).
- Se o preview desenha direto com o `egui::Painter` ou rasteriza, e a organização interna dos módulos.
- Os nomes exatos dos textos em inglês, respeitando o limite de largura.
