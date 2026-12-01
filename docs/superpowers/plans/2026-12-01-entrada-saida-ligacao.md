# Entrada, saída e ligação pelo ponto mais próximo: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Objetivo:** fazer preenchimento e satin terminarem de fato no ponto de saída, ligar objetos com `join` e letras de um texto pelos pontos mais próximos, e dar ao agente (MCP) e à tela o controle disso.

**Arquitetura:** tudo é decidido no planejador (`plan_shown`, `src/design.rs`) a cada planejamento. Um pedaço (`Piece`) pode ser dividido em dois para terminar num ponto interno; o par de pontos mais próximos entre dois contornos dá a saída de um e a entrada do outro; um texto com ligação é bordado letra por letra, em trechos (`Stretch`) com entrada e saída próprias. O agente e a tela só gravam parâmetros (`Params::link`, `start`, `end`, `letters`).

**Tecnologia:** Rust (crate `zigzag`, binário `zigzag-studio` com a feature `gui`), egui/egui_kittest nos testes da interface, gettext (`po/`) nas traduções.

**Spec:** `docs/superpowers/specs/2026-11-30-entrada-saida-ligacao-design.md`. Quem executa lê o spec e este plano.

## Restrições globais

- Tolerância da saída: `const LINK_TOLERANCE: f64 = 15.0;` em `src/design.rs`, em unidades de desenho (0,1 mm), ou seja, 1,5 mm.
- Ligação padrão de texto novo: `pub const DEFAULT_LINK: (f64, Join) = (3.0, Join::Jump);` em `src/params.rs` (limite em mm, modo). Só texto criado por `Document::add_lettering`; textos já salvos não mudam.
- Documentos sem `end`, `join`, `link` nem `letters` com `j`/`r` devem planejar exatamente como antes.
- Texto que o agente lê (esquemas e descrições das ferramentas, resultados, instruções no início de `src/studio/tools.rs`) fica em inglês e não passa por `tr()`. Texto da interface passa por `tr()`/`trc()` e pelo fluxo de `po/README.md`.
- O repositório é um fork de `simpsoka/zigzag`: mudanças concentradas, sem reformatar arquivos inteiros (não rodar `cargo fmt` no projeto; o código não segue o rustfmt). Comentários explicam o porquê, no estilo do arquivo; testes no módulo `tests` do próprio arquivo.
- Testes existentes continuam passando. Só podem mudar: os dois `< 2.0` dos testes de ponto final (Tarefa 1); testes cujo resultado muda porque `join` passa a ligar pelos pontos mais próximos (Tarefa 2); e testes de letreiro sobre outro assunto que passam a marcar `params.link = None`, porque o texto novo nasce ligado (Tarefa 3). Cada mudança leva um comentário dizendo por quê.
- Commits: em máquina sem identidade do git configurada, usar `git -c user.name=artapo -c user.email=211977470+artapo@users.noreply.github.com commit …`. Toda mensagem termina com `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Trabalho no branch `feat/entrada-saida-ligacao`, criado a partir de `spec/entrada-saida-ligacao`.
- Comandos: motor `cargo test --lib <caminho>`; estúdio `cargo test --features gui --bin zigzag-studio <caminho>`.

## Foco da revisão

Situações que o spec implica e que nenhum teste "do caminho feliz" exercita, da mais provável à menos:

1. **Espaço e quebra de linha entre letras.** O glifo do espaço não tem pedaços; a ligação considera a próxima letra que tem pontos, e o vão entre palavras normalmente passa do limite e corta. (Teste na Tarefa 4.)
2. **Letra de vários pedaços** (o pingo do i, acento). O pedaço que contém a saída fica por último, e não aparecem cortes a mais dentro da letra. (Teste na Tarefa 4.)
3. **Fonte cursiva em que as letras viram um contorno só**, atravessando vários glifos. Nada quebra: o contorno conta como uma letra, a do seu centro, e não surgem cortes a mais. (Teste na Tarefa 4.)
4. **`join` para um objeto de outra cor, ou depois de uma parada.** Não há ligação a calcular; o plano fica igual ao de hoje. (Teste na Tarefa 2.)
5. **Letra de satin com várias colunas (E) num texto ligado.** A ligação não acrescenta cortes nem saltos dentro da letra. (Teste na Tarefa 4.)

---

### Tarefa 1: a saída é honrada no preenchimento e no satin

**Arquivos:**
- Modificar: `src/stitch/satin.rs` (`column_with_laps`, linha 1040; chamador na linha 3108)
- Modificar: `src/design.rs` (`Piece`, linhas 501-570; `satin_pieces_strip`, linhas 2023-2112; escolha do pedaço final `ender`, linhas 4591-4612; "Finish at the end point", linhas 4978-4987; `Design`, linhas 38-80)
- Testes: `src/design.rs`, módulo `tests`

**Interfaces:**
- Produz:
  - `const LINK_TOLERANCE: f64 = 15.0;`
  - `Piece::top_from: usize` e `Piece::alt_top_from: usize`: índice, em `pts` e em `alt`, onde começam os pontos que aparecem (a última passada). Zero em todo pedaço, exceto coluna de satin com reforço, onde vale o comprimento do reforço. Os construtores `reversible`, `fixed` e `ring` põem zero.
  - `satin::column_with_laps(r: &Rails, p: &SatinParams, laps: &Laps) -> (Polyline, Option<Polyline>, usize)`: o terceiro valor é `underlay_pts.len()`.
  - `fn split_to_end(piece: &Piece, e: P) -> Option<(Piece, Piece)>`: devolve `(primeiro, último)`, os dois `Piece::fixed`, de modo que bordar o primeiro e depois o último termina perto de `e`.
  - `pub struct Exit { pub shape: usize, pub letter: Option<usize>, pub wanted: P, pub reached: P }` e o campo `pub exits: Vec<Exit>` em `Design`: uma entrada por saída pedida (explícita ou calculada) que o planejador tentou honrar.

- [ ] **Passo 1: escrever os testes que falham**

Em `src/design.rs`, módulo `tests` (os auxiliares `shape`, `fill`, `sq`, `plan` já existem):

```rust
/// Todos os pontos do bloco, em ordem.
fn all_points(d: &Design) -> Vec<P> {
    d.blocks.iter().flat_map(|b| b.runs.iter().flat_map(|r| r.pts.clone())).collect()
}

#[test]
fn a_fill_ends_at_a_side_exit_along_a_row() {
    let mut sh = shape(fill(sq(0.0, 0.0, 200.0)), Kind::Fill, [0; 3]);
    sh.params.angle = Some(0.0);
    let e = P::new(200.0, 100.0);
    sh.params.end = outline_param(&sh.geometry, e);
    let d = plan("p", &[sh], &PlanOptions::default());
    let pts = all_points(&d);
    let n = pts.len();
    assert!(pts[n - 1].dist(e) <= LINK_TOLERANCE, "{:?}", pts[n - 1]);
    let last = pts[n - 1] - pts[n - 2];
    assert!(last.x.abs() > last.y.abs(), "the last stitch lies along a row, not up the side: {last:?}");
    assert_eq!(crate::checks::exposed_travel(&d), []);
    assert_eq!(d.trim_count(), 0);
    assert_eq!(d.exits.len(), 1);
    assert!(d.exits[0].reached.dist(e) <= LINK_TOLERANCE);
}

#[test]
fn a_fill_enters_and_leaves_on_the_same_side() {
    let mut sh = shape(fill(sq(0.0, 0.0, 200.0)), Kind::Fill, [0; 3]);
    sh.params.angle = Some(0.0);
    let (s, e) = (P::new(200.0, 20.0), P::new(200.0, 180.0));
    sh.params.start = outline_param(&sh.geometry, s);
    sh.params.end = outline_param(&sh.geometry, e);
    let d = plan("p", &[sh], &PlanOptions::default());
    let pts = all_points(&d);
    assert!(pts[0].dist(s) <= LINK_TOLERANCE);
    assert!(pts[pts.len() - 1].dist(e) <= LINK_TOLERANCE);
    assert_eq!(crate::checks::exposed_travel(&d), []);
    assert_eq!(d.trim_count(), 0);
}

#[test]
fn a_small_fill_ends_near_its_exit_without_a_lead() {
    // Uma flor de 4 mm.
    let mut sh = shape(fill(sq(0.0, 0.0, 40.0)), Kind::Fill, [0; 3]);
    sh.params.angle = Some(0.0);
    let e = P::new(40.0, 20.0);
    sh.params.end = outline_param(&sh.geometry, e);
    let d = plan("p", &[sh], &PlanOptions::default());
    let pts = all_points(&d);
    assert!(pts[pts.len() - 1].dist(e) <= LINK_TOLERANCE, "{:?}", pts[pts.len() - 1]);
    assert_eq!(crate::checks::exposed_travel(&d), []);
}

#[test]
fn a_satin_column_ends_mid_column_on_its_own_stitches() {
    let mut sh = shape(
        Geometry::Stroke { lines: vec![(vec![P::new(0.0, 0.0), P::new(300.0, 0.0)], false)], width: 20.0 },
        Kind::Satin,
        [0; 3],
    );
    sh.params.end = Some(0.5); // (150, 0)
    let d = plan("p", &[sh], &PlanOptions::default());
    let pts = all_points(&d);
    let n = pts.len();
    assert!(pts[n - 1].dist(P::new(150.0, 0.0)) <= LINK_TOLERANCE, "{:?}", pts[n - 1]);
    // Termina no zigue-zague da cobertura, não numa linha pelo meio da coluna.
    assert!(pts[n - 1].y.signum() != pts[n - 2].y.signum());
    assert!(pts[n - 2].y.signum() != pts[n - 3].y.signum());
    assert_eq!(d.trim_count(), 0);
    assert_eq!(crate::checks::exposed_travel(&d), []);
}
```

- [ ] **Passo 2: rodar e ver falhar**

Run: `cargo test --lib design::tests::a_fill_ends_at_a_side_exit_along_a_row design::tests::a_satin_column`
Expected: FAIL (não compila: `LINK_TOLERANCE` e `Design::exits` não existem). Depois de declarar só os dois, falha nas asserções da última costura, porque hoje o ZigZag puxa uma linha reta até a saída.

- [ ] **Passo 3: `column_with_laps` devolve onde começa a cobertura**

Mudar a assinatura como em "Interfaces" e atualizar os três chamadores. Em `satin_pieces_strip`, gravar o terceiro valor de cada chamada em `top_from` (de `fwd`) e em `alt_top_from` (de `alt`).

- [ ] **Passo 4: implementar `split_to_end`**

Para cada base (`pts` com `top_from`; `alt` com `alt_top_from`, se houver), e para cada `j` de `from` até `base.len() - 2`: o primeiro é `base[..=j]` e o último é `base[j + 1..]` invertido, que termina em `base[j + 1]`. Escolher a base e o `j` que levam `base[j + 1]` mais perto de `e`. Devolver `None` se isso não terminar mais perto de `e` do que o pedaço inteiro termina hoje (o menor entre `pts.last()` e `alt.last()`). O primeiro leva `column: None` e o último mantém `column` do pedaço; nenhum dos dois leva `sewn`/`alt_sewn`.

```rust
// ponytail: a coluna dividida perde as voltas por baixo da vizinha (laps)
// na saída; recalcular os laps das metades se a emenda aparecer.
```

O porquê da ordem, para o comentário no código: o primeiro termina na saída e a linha volta escondida por baixo da parte que ainda falta (fileiras não bordadas, ou a cobertura do satin ainda por vir sobre o reforço já feito); o último borda essa parte de volta até a saída.

- [ ] **Passo 5: usar a divisão no pedaço final e tirar a linha reta**

No cálculo de `ender`: se o objeto é `Kind::Fill` ou `Kind::Satin` e o pedaço escolhido termina a mais de `LINK_TOLERANCE` de `e`, trocar esse pedaço pelo resultado de `split_to_end`: o último fica no lugar dele (e é o novo `ender`, com `alt = false`), e o primeiro entra no grupo como um pedaço comum. No bloco "Finish at the end point" (linhas 4978-4987), não acrescentar a linha reta quando o objeto é `Kind::Fill` ou `Kind::Satin`. Os outros tipos de ponto ficam como estão.

Ao costurar o último pedaço do objeto com saída pedida, empurrar `Exit { shape: si, letter: None, wanted: e, reached: <último ponto costurado> }` em `design.exits`.

- [ ] **Passo 6: rodar os testes novos**

Run: `cargo test --lib design::tests::a_fill_ design::tests::a_small_fill design::tests::a_satin_column`
Expected: PASS

- [ ] **Passo 7: relaxar os dois testes antigos e rodar a suíte do motor**

Em `start_and_end_points_place_the_first_and_last_stitch` e `the_end_point_piece_is_sewn_last_among_several`, trocar `< 2.0` por `<= LINK_TOLERANCE`, com um comentário: a saída agora é a última fileira, e não uma linha reta até o ponto.

Run: `cargo test --lib`
Expected: PASS

- [ ] **Passo 8: commit**

```bash
git add src/design.rs src/stitch/satin.rs
git commit -m "Honour a fill's or satin's exit point by splitting its last piece"
```

---

### Tarefa 2: `join` liga pelos pontos mais próximos

**Arquivos:**
- Modificar: `src/design.rs` (`ShapeEdges`, linhas 3267-3283; `plan_shown`: depois de montar `entries`, linha ~3915; `start_at`/`end_at`, linhas 4002-4009)
- Testes: `src/design.rs`, módulo `tests`

**Interfaces:**
- Consome: `LINK_TOLERANCE`, `split_to_end` e `Design::exits` da Tarefa 1.
- Produz:
  - `fn segment_closest(s: (P, P), t: (P, P)) -> (P, P)`: os pontos mais próximos entre dois segmentos.
  - `fn closest_points(a: &ShapeEdges, b: &ShapeEdges) -> Option<(P, P, f64)>`: o ponto de `a` e o de `b` mais próximos, e o vão (distância menos as duas meias larguras, nunca negativo). Mesma poda por caixa de `object_gap_edges`. `None` se um dos dois não tem arestas.
  - `fn nearest_on(e: &ShapeEdges, p: P) -> Option<P>`: o ponto das arestas mais perto de `p`.
  - `ShapeEdges::of_lines(lines: &[(&[P], bool)], half_width: f64) -> ShapeEdges` (polilinhas, fechada ou não), para a Tarefa 4.
  - Dentro de `plan_shown`: `link_start: Vec<Option<P>>` e `link_end: Vec<Option<P>>`, por índice de `entries`.

- [ ] **Passo 1: escrever os testes que falham**

```rust
/// Um retângulo de `w` por `h` com o canto em (x, y).
fn rect(x: f64, y: f64, w: f64, h: f64) -> Polyline {
    vec![P::new(x, y), P::new(x + w, y), P::new(x + w, y + h), P::new(x, y + h)]
}

#[test]
fn a_jump_goes_between_the_nearest_points() {
    use crate::params::Join;
    let mut a = shape(fill(rect(0.0, 0.0, 100.0, 400.0)), Kind::Fill, [0; 3]);
    a.params.angle = Some(0.0);
    a.params.join = Some(Join::Jump);
    let b = shape(fill(sq(150.0, 190.0, 20.0)), Kind::Fill, [0; 3]);
    let d = plan("p", &[a, b], &PlanOptions::default());
    let runs = &d.blocks[0].runs;
    assert_eq!(runs.len(), 2);
    assert!(!runs[1].trim_before, "a jump, not a cut");
    let jump = runs[0].pts.last().unwrap().dist(runs[1].pts[0]);
    assert!(jump <= 50.0 + 2.0 * LINK_TOLERANCE, "{jump}");
    assert_eq!(crate::checks::exposed_travel(&d), []);
}

#[test]
fn an_explicit_end_wins_over_the_nearest_point() {
    use crate::params::Join;
    let mut a = shape(fill(rect(0.0, 0.0, 100.0, 400.0)), Kind::Fill, [0; 3]);
    a.params.join = Some(Join::Jump);
    let corner = P::new(0.0, 400.0);
    a.params.end = outline_param(&a.geometry, corner);
    let b = shape(fill(sq(150.0, 190.0, 20.0)), Kind::Fill, [0; 3]);
    let d = plan("p", &[a, b], &PlanOptions::default());
    let runs = &d.blocks[0].runs;
    assert!(runs[0].pts.last().unwrap().dist(corner) <= LINK_TOLERANCE);
    // E a entrada de B é o ponto de B mais perto dessa saída: o canto de baixo à esquerda.
    assert!(runs[1].pts[0].dist(P::new(150.0, 210.0)) <= LINK_TOLERANCE);
}

#[test]
fn an_explicit_start_on_the_next_wins_over_the_nearest_point() {
    use crate::params::Join;
    let mut a = shape(fill(rect(0.0, 0.0, 100.0, 400.0)), Kind::Fill, [0; 3]);
    a.params.join = Some(Join::Jump);
    let mut b = shape(fill(sq(150.0, 190.0, 20.0)), Kind::Fill, [0; 3]);
    let top = P::new(170.0, 190.0);
    b.params.start = outline_param(&b.geometry, top);
    let d = plan("p", &[a, b], &PlanOptions::default());
    let runs = &d.blocks[0].runs;
    assert!(runs[1].pts[0].dist(top) <= LINK_TOLERANCE);
    assert!(runs[0].pts.last().unwrap().dist(P::new(100.0, 190.0)) <= LINK_TOLERANCE);
}

#[test]
fn a_join_to_another_thread_or_past_a_stop_links_nothing() {
    use crate::params::Join;
    let mut a = shape(fill(rect(0.0, 0.0, 100.0, 400.0)), Kind::Fill, [0; 3]);
    let other = shape(fill(sq(150.0, 190.0, 20.0)), Kind::Fill, [200, 0, 0]);
    let plain = plan("p", &[a.clone(), other.clone()], &PlanOptions::default());
    a.params.join = Some(Join::Jump);
    let joined = plan("p", &[a.clone(), other], &PlanOptions::default());
    assert_eq!(joined.blocks[0].runs[0].pts, plain.blocks[0].runs[0].pts);
    let same = shape(fill(sq(150.0, 190.0, 20.0)), Kind::Fill, [0; 3]);
    let mut stopped = a.clone();
    stopped.params.stop = Some(true);
    let mut unjoined = stopped.clone();
    unjoined.params.join = None;
    assert_eq!(
        plan("p", &[stopped, same.clone()], &PlanOptions::default()).blocks[0].runs[0].pts,
        plan("p", &[unjoined, same], &PlanOptions::default()).blocks[0].runs[0].pts,
    );
}
```

- [ ] **Passo 2: rodar e ver falhar**

Run: `cargo test --lib design::tests::a_jump_goes design::tests::an_explicit`
Expected: FAIL nas asserções de distância (hoje A termina na última fileira, embaixo).

- [ ] **Passo 3: implementar `segment_closest`, `closest_points`, `nearest_on` e `ShapeEdges::of_lines`**

`closest_points` repete o laço de `object_gap_edges`, guardando o par de pontos do melhor segmento em vez de só a distância.

- [ ] **Passo 4: calcular as ligações entre objetos**

Depois de montar `entries`, para cada par `entries[k]`, `entries[k + 1]`: a forma de A é `joined` ou `shapes[si]`, e a geometria é a efetiva (`geometry[si]`, ou a de `joined`). Há ligação quando A tem `join`, não tem `trim` nem `stop`, B não tem `trim_before` e as duas têm a mesma cor (`shape.color`). Com ligação:
- `end` de A e `start` de B marcados: nada a calcular.
- só `end` de A: `link_start[k + 1] = nearest_on(B, outline_at(A, end))`.
- só `start` de B: `link_end[k] = nearest_on(A, outline_at(B, start))`.
- nenhum: `closest_points(A, B)` dá `link_end[k]` e `link_start[k + 1]`.

No laço de `entries` (que passa a ser `enumerate()`), `start_at` e `end_at` caem para `link_start[k]` e `link_end[k]` quando o parâmetro explícito não existe. Guardar `end_is_explicit = shape.params.end.is_some()`: a linha reta do "Finish at the end point" (que a Tarefa 1 já tirou de preenchimento e satin) só é costurada com `end` explícito, nunca para uma saída calculada.

- [ ] **Passo 5: rodar os testes novos e a suíte do motor**

Run: `cargo test --lib design::tests::a_jump_goes design::tests::an_explicit design::tests::a_join_to_another`
Expected: PASS

Run: `cargo test --lib`
Expected: PASS. Um teste existente que mudar só porque `join` agora liga pelos pontos mais próximos é atualizado com o novo valor e um comentário; qualquer outra falha é defeito.

- [ ] **Passo 6: commit**

```bash
git add src/design.rs
git commit -m "Link objects joined by a jump or a run at their nearest points"
```

---

### Tarefa 3: o parâmetro de ligação dos textos

**Arquivos:**
- Modificar: `src/params.rs` (campo junto de `letters`, linha ~311; `set`, linha ~806; `tokens`, linha ~864)
- Modificar: `src/document/lettering.rs` (`add_lettering`, linha 678)
- Modificar: `src/document/mod.rs` (`letter_marks`, linha 1263)
- Testes: `src/params.rs` e `src/document/lettering.rs`, módulos `tests`

**Interfaces:**
- Produz:
  - `Params::link: Option<(f64, Join)>`: ligação automática das letras de um texto, limite em mm e modo. `None` desliga. No id: `link=3j`, `link=2.5r` (número com `fmt_num`, seguido de `j` ou `r`).
  - `pub const DEFAULT_LINK: (f64, Join) = (3.0, Join::Jump);`
  - `Document::letter_marks()` passa a incluir os textos com `params.link` marcado, mesmo sem `letters`.

- [ ] **Passo 1: escrever os testes que falham**

Em `src/params.rs`:

```rust
#[test]
fn a_text_link_is_kept_in_the_name() {
    let mut p = Params::default();
    p.link = Some((2.5, Join::Run));
    assert!(p.tokens().contains(&"link=2.5r".to_string()), "{:?}", p.tokens());
    assert_eq!(Params::parse(&p.tokens().join("_")), p);
    assert_eq!(Params::parse("t_link=3j").link, Some((3.0, Join::Jump)));
    assert_eq!(Params::parse("t_link=3x").link, None);
}
```

Em `src/document/lettering.rs`:

```rust
#[test]
fn a_new_text_links_its_letters_by_default() {
    let mut d = Document::empty();
    let spec = TextSpec { text: "Elisa".into(), ..TextSpec::default() };
    let i = d.add_lettering(&spec, (0.0, 0.0)).unwrap();
    assert_eq!(d.shapes[i].params.link, Some(crate::params::DEFAULT_LINK));
    assert!(d.letter_marks().iter().any(|(k, _)| *k == i));
    // E fica gravado: salvar e reabrir mantém.
    let back = Document::from_svg(&d.to_svg().unwrap(), "t", None).unwrap();
    assert_eq!(back.shapes[i].params.link, Some(crate::params::DEFAULT_LINK));
}
```

- [ ] **Passo 2: rodar e ver falhar**

Run: `cargo test --lib params::tests::a_text_link document::lettering::tests::a_new_text_links`
Expected: FAIL (o campo não existe)

- [ ] **Passo 3: implementar o campo, o token e o padrão**

`add_lettering` (a pública, não `add_lettering_named`, que também serve para converter contornos de volta em texto e deve manter os parâmetros que já existiam) marca `params.link = Some(DEFAULT_LINK)` no texto criado. `letter_marks` aceita o texto quando `letters` não está vazio ou quando `link` está marcado.

- [ ] **Passo 4: rodar os testes e a suíte**

Run: `cargo test --lib`
Expected: PASS. Testes de letreiro que mudarem de contagem de cortes porque o texto novo agora nasce ligado são atualizados para marcar `params.link = None` antes de planejar, quando o teste for sobre outra coisa; nunca para esconder uma regressão.

- [ ] **Passo 5: commit**

```bash
git add src/params.rs src/document/lettering.rs src/document/mod.rs
git commit -m "Add a text's letter link setting, on by default for new texts"
```

---

### Tarefa 4: letras bordadas em ordem, ligadas pelos pontos mais próximos

**Arquivos:**
- Modificar: `src/design.rs` (`plan_shown`: montagem da fila de grupos e das partes, linhas 4517-4560; laço de escolha dos pedaços, linhas 4560-5125; decisão da ligação entre letras, linhas 5000-5060)
- Testes: `src/design.rs` e `src/document/lettering.rs`, módulos `tests`

**Interfaces:**
- Consome: `LINK_TOLERANCE`, `split_to_end`, `Exit` (Tarefa 1); `closest_points`, `ShapeEdges::of_lines` (Tarefa 2); `Params::link` (Tarefa 3).
- Produz:
  - `struct Stretch { groups: Vec<(usize, Vec<Piece>)>, start: Option<P>, end: Option<P>, letter: Option<usize> }`: grupos de um objeto bordados juntos (o objeto inteiro, uma parte separada de um preenchimento ou uma letra), com a entrada e a saída desse trecho.
  - `Exit::letter` preenchido com o glifo quando a saída é de uma letra.

- [ ] **Passo 1: refatorar o laço para trechos, sem mudar o resultado**

A fila de grupos e a lista `parts` viram uma lista de `Stretch`. Sem letras: um único trecho com todos os grupos, `start = start_at` e `end = end_at`; com `islands`, um trecho por parte, sem entrada nem saída, escolhidos pelo mais próximo, como hoje. Tudo que hoje olha `start_at`, `end_at`, `first` e `gi == last_group` passa a olhar o trecho em curso: a entrada vale para o primeiro pedaço do trecho; a saída e o `ender` valem para o último grupo do trecho. A saída explícita do objeto continua valendo só no último trecho.

Run: `cargo test --lib`
Expected: PASS, sem mudar nenhum teste.

Commit: `git commit -m "Sew an object's groups in stretches with their own entry and exit"`

- [ ] **Passo 2: escrever os testes que falham**

```rust
/// O espaço de um glifo, de x0 a x1.
fn glyph(x0: f64, x1: f64, after: Option<crate::params::Link>) -> LetterMark {
    LetterMark { corners: [P::new(x0, -10.0), P::new(x1, -10.0), P::new(x1, 110.0), P::new(x0, 110.0)], after }
}

/// Um texto de letras quadradas de 10 mm, uma por anel.
fn squares_text(xs: &[f64], link: Option<(f64, crate::params::Join)>) -> Shape {
    let mut s = shape(
        Geometry::Fill { rings: xs.iter().map(|&x| sq(x, 0.0, 100.0)).collect(), rule: FillRule::EvenOdd },
        Kind::Fill,
        [0; 3],
    );
    s.params.link = link;
    s
}

#[test]
fn a_linked_text_jumps_short_gaps_and_cuts_long_ones() {
    use crate::params::Join;
    // 2 mm entre a primeira e a segunda letra; 6 mm até a terceira.
    let s = squares_text(&[0.0, 120.0, 280.0], Some((3.0, Join::Jump)));
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(-5.0, 110.0, None), glyph(110.0, 250.0, None), glyph(250.0, 400.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    let runs = &d.blocks[0].runs;
    assert_eq!(runs.len(), 3, "one run a letter");
    assert!(!runs[1].trim_before && runs[2].trim_before);
    assert_eq!(d.trim_count(), 1);
    let jump = runs[0].pts.last().unwrap().dist(runs[1].pts[0]);
    assert!(jump <= 20.0 + 2.0 * LINK_TOLERANCE, "{jump}");
    assert_eq!(crate::checks::exposed_travel(&d), []);
}

#[test]
fn letters_follow_the_text_order_not_the_nearest() {
    use crate::params::Join;
    // O texto vai da direita para a esquerda: o glifo 0 é o anel da direita.
    let s = squares_text(&[0.0, 120.0, 240.0], Some((3.0, Join::Jump)));
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(230.0, 400.0, None), glyph(110.0, 230.0, None), glyph(-5.0, 110.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    let xs: Vec<f64> = d.blocks[0].runs.iter().map(|r| r.pts[r.pts.len() / 2].x).collect();
    assert!(xs.windows(2).all(|w| w[0] > w[1]), "right to left: {xs:?}");
}

#[test]
fn what_a_letter_says_wins_over_the_automatic_link() {
    use crate::params::{Join, Link};
    let s = squares_text(&[0.0, 120.0, 280.0], Some((3.0, Join::Jump)));
    // Corte pedido onde a ligação automática saltaria, e salto pedido onde ela cortaria.
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(-5.0, 110.0, Some(Link::Trim)), glyph(110.0, 250.0, Some(Link::Jump)), glyph(250.0, 400.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    let runs = &d.blocks[0].runs;
    assert!(runs[1].trim_before && !runs[2].trim_before);
    let jump = runs[1].pts.last().unwrap().dist(runs[2].pts[0]);
    assert!(jump <= 60.0 + 2.0 * LINK_TOLERANCE, "{jump}");
}

#[test]
fn a_letter_with_jump_links_nearest_even_with_the_link_off() {
    use crate::params::Link;
    let s = squares_text(&[0.0, 120.0], None);
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(-5.0, 110.0, Some(Link::Jump)), glyph(110.0, 250.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    let runs = &d.blocks[0].runs;
    let jump = runs[0].pts.last().unwrap().dist(runs[1].pts[0]);
    assert!(jump <= 20.0 + 2.0 * LINK_TOLERANCE, "{jump}");
}

#[test]
fn a_space_between_letters_is_skipped() {
    use crate::params::Join;
    // "A B": o glifo 1 é o espaço, sem pedaços; o vão de A a B é de 2 mm, então liga.
    let s = squares_text(&[0.0, 120.0], Some((3.0, Join::Jump)));
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(-5.0, 105.0, None), glyph(105.0, 115.0, None), glyph(115.0, 250.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    assert_eq!(d.trim_count(), 0);
}

#[test]
fn a_letter_in_several_pieces_ends_on_the_piece_nearest_the_next() {
    use crate::params::Join;
    // Um "i": haste e pingo no mesmo glifo; depois outra letra à direita, a 2 mm da haste.
    let mut s = shape(
        Geometry::Fill {
            rings: vec![rect(0.0, 30.0, 30.0, 70.0), sq(0.0, 0.0, 20.0), sq(50.0, 30.0, 70.0)],
            rule: FillRule::EvenOdd,
        },
        Kind::Fill,
        [0; 3],
    );
    s.params.link = Some((3.0, Join::Jump));
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(-5.0, 40.0, None), glyph(40.0, 200.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    // A saída do i fica na haste (y de 30 a 100), não no pingo (y até 20): o pingo vai antes.
    let exit = d.exits.iter().find(|x| x.letter == Some(0)).expect("the i's exit");
    assert!(exit.reached.y >= 30.0, "{:?}", exit.reached);
    assert!(exit.reached.dist(exit.wanted) <= LINK_TOLERANCE);
    assert_eq!(d.trim_count(), 0, "2 mm to the next letter: a jump");
}

#[test]
fn a_joined_script_word_counts_as_one_letter() {
    use crate::params::Join;
    // Um contorno só que atravessa os glifos 0 e 1 (letras cursivas unidas) e uma letra solta.
    let mut s = squares_text(&[0.0, 260.0], Some((3.0, Join::Jump)));
    if let Geometry::Fill { rings, .. } = &mut s.geometry {
        rings[0] = rect(0.0, 0.0, 230.0, 100.0);
    }
    let opt = PlanOptions {
        letters: vec![(0, vec![glyph(-5.0, 110.0, None), glyph(110.0, 240.0, None), glyph(240.0, 400.0, None)])],
        ..PlanOptions::default()
    };
    let d = plan("p", &[s], &opt);
    // 3 mm entre a palavra e a letra solta: liga, sem cortes.
    assert_eq!(d.trim_count(), 0);
}
```

Em `src/document/lettering.rs` (foco da revisão 5):

```rust
#[test]
fn a_linked_text_adds_no_cuts_or_jumps_inside_its_letters() {
    // "EF" em satin, na fonte padrão: o E tem várias colunas.
    let mut d = Document::empty();
    let spec = TextSpec { text: "EF".into(), size_mm: 20.0, ..TextSpec::default() };
    let i = d.add_lettering(&spec, (0.0, 0.0)).unwrap();
    let marks = d.letter_places(i, &[]);
    // Fronteiras de corrida (corte ou salto) cujos dois lados estão na mesma letra.
    let inside = |design: &crate::design::Design| -> usize {
        design.blocks.iter().flat_map(|b| b.runs.windows(2)).filter(|w| {
            let (a, b) = (*w[0].pts.last().unwrap(), w[1].pts[0]);
            crate::design::letter_at(&marks, a) == crate::design::letter_at(&marks, b)
        }).count()
    };
    let linked = crate::design::plan("p", &d.shapes, &d.plan_options());
    d.shapes[i].params.link = None;
    let plain = crate::design::plan("p", &d.shapes, &d.plan_options());
    assert!(inside(&linked) <= inside(&plain), "{} > {}", inside(&linked), inside(&plain));
}
```

- [ ] **Passo 3: rodar e ver falhar**

Run: `cargo test --lib design::tests::a_linked_text design::tests::letters_follow design::tests::what_a_letter design::tests::a_letter_ design::tests::a_space design::tests::a_joined_script document::lettering::tests::a_linked_text`
Expected: FAIL (hoje as letras cortam entre si e a ordem é a do mais próximo)

- [ ] **Passo 4: implementar os trechos por letra**

Vale para um objeto com marcas de letras (`letter_marks`) quando `params.link` está marcado ou alguma letra tem `Link::Jump`/`Link::Run`:

1. O glifo de cada pedaço é `letter_at(marks, média dos pontos do pedaço)`, a mesma regra de `letter_now`.
2. As arestas de cada glifo: cada anel (preenchimento) ou linha (traço) da geometria efetiva vai para `letter_at(marks, média dos seus pontos)`; `ShapeEdges::of_lines` monta as arestas de cada glifo (meia largura do traço, se for traço).
3. Glifos com pedaços, em ordem crescente de índice (ordem do texto). Entre um glifo `g` e o seguinte `h` com pedaços: `marks[g].after` decide se existir (`Trim` corta; `Jump`/`Run` ligam por esse modo); senão, com `link = Some((mm, modo))`, liga por esse modo se o vão de `closest_points` for no máximo `mm * 10.0`, e corta se for maior; sem `link`, fica como hoje (o planejador decide). Ligando, a saída de `g` e a entrada de `h` são os dois pontos de `closest_points`.
4. Um trecho por glifo, na ordem do texto, com seus grupos na ordem original; `start` do primeiro trecho é `start_at` do objeto, e `end` do último é `end_at`; entre letras ligadas, `end` e `start` vêm do passo 3.
5. Na passagem de uma letra para outra (linhas 5000-5010), a decisão do passo 3 entra onde hoje entra `marks[a].after`. O caminho escondido que o planejador encontrar continua vencendo o salto, como já acontece com `letters`.
6. A saída de cada letra entra em `design.exits` com `letter: Some(g)`.

Se `a_linked_text_adds_no_cuts_or_jumps_inside_its_letters` falhar porque a busca de ordem das colunas de satin (a que conta cortes) fica desligada num grupo com saída, manter a busca nesse grupo, trocando `reaches_next` por `|p| p.dist(end) <= LINK_TOLERANCE`, e dividir a última coluna com `split_to_end` quando ela terminar mais longe que a tolerância.

- [ ] **Passo 5: rodar os testes novos e as suítes**

Run: `cargo test --lib`
Expected: PASS

- [ ] **Passo 6: commit**

```bash
git add src/design.rs src/document/lettering.rs
git commit -m "Sew a linked text letter by letter, linked at the nearest points"
```

---

### Tarefa 5: `route_mm` acompanha as transformações

**Arquivos:**
- Modificar: `src/document/edit.rs` (`Document::transform`, linhas 241-330)
- Teste: `src/document/mod.rs`, módulo `tests` (ao lado do teste de `via` da linha ~2093)

**Interfaces:**
- Consome: `crate::geom::affine_apply`.

- [ ] **Passo 1: escrever o teste que falha**

```rust
#[test]
fn a_thread_route_moves_with_its_object() {
    // Dois retângulos; o segundo recebe a linha por um caminho desenhado à mão.
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="50mm" viewBox="0 0 100 50">
        <rect id="a" x="0" y="0" width="10" height="10" fill="#aa0000"/>
        <rect id="b_via=10:0+20:5" x="40" y="0" width="10" height="10" fill="#aa0000"/>
    </svg>"##;
    let mut d = Document::from_svg(svg, "routes", None).unwrap();
    let b = d.shapes.iter().position(|s| s.params.via.is_some()).unwrap();
    let uid = d.shapes[b].uid;
    // 5 mm para a direita (50 unidades de desenho).
    d.transform(&[b], crate::geom::translation(P::new(50.0, 0.0))).unwrap();
    let b = d.shapes.iter().position(|s| s.uid == uid).unwrap();
    assert_eq!(d.shapes[b].params.via, Some(vec![(15.0, 0.0), (25.0, 5.0)]));
    let back = Document::from_svg(&d.to_svg().unwrap(), "routes", None).unwrap();
    assert!(back.shapes.iter().any(|s| s.params.via == Some(vec![(15.0, 0.0), (25.0, 5.0)])));
}
```

- [ ] **Passo 2: rodar e ver falhar**

Run: `cargo test --lib document::tests::a_thread_route_moves`
Expected: FAIL (via continua em (10, 0))

- [ ] **Passo 3: implementar**

No laço do fim de `transform` que já ajusta `params.angle` (linhas 309-316), para cada forma transformada (`uids`) com `via` marcado: cada ponto vai para unidades (× 10), recebe `affine_apply(m, …)`, volta para mm e é arredondado a 0,1 mm, como `set_object` grava. `via = Some(vec![])` ("direct") fica como está.

- [ ] **Passo 4: rodar e ver passar; rodar a suíte**

Run: `cargo test --lib`
Expected: PASS

- [ ] **Passo 5: commit**

```bash
git add src/document/edit.rs src/document/mod.rs
git commit -m "Move a hand-drawn thread route with its object"
```

---

### Tarefa 6: o agente (MCP)

**Arquivos:**
- Modificar: `src/studio/tools.rs` (instruções do agente, linhas 19-28; esquema de `set_object`, linhas 389-428; `text_props`, linhas 217-245; descrições de `add_text`/`edit_text`/`get_cuts`; leitura dos argumentos de `set_object`, linhas ~3920-3970; `add_text`/`edit_text`, linhas 2201-2245; `object_json`, linhas ~1500-1520; `cuts_json`, linhas 1946-2000)
- Testes: `src/studio/tools.rs`, módulo `tests`

**Interfaces:**
- Consome: `Design::exits` e `Exit` (Tarefa 1); `Params::link`, `DEFAULT_LINK` (Tarefa 3); `outline_at`, `outline_param`, `letter_at` de `zigzag::design`.
- Produz (para o agente, em inglês):
  - `set_object`: `start_mm` e `end_mm`, `[x, y]` em mm a partir do centro do bastidor ou `null`; gravados com `outline_param`.
  - `add_text` e `edit_text`: `link_gap_mm` (número; `null` desliga), `link` (`"jump"` ou `"run"`) e `letters` (lista de `{ "letter": <índice do glifo>, "after": "trim" | "jump" | "run" | null }`, que só substitui as letras citadas).
  - `get_cuts`: novos arrays `links` (`how`: `"jump"`, `"run"`, `"routed"`, `"hidden"`; `after`, `begins_on`, `after_letter`/`begins_letter` quando for texto, `from_mm`, `to_mm`, `gap_mm`) e `exits` (`object`, `letter`, `wanted_mm`, `reached_mm`, `miss_mm`).
  - `get_design`: por objeto, `start_mm`/`end_mm` quando marcados e, num texto, `link: { "gap_mm": …, "by": "jump" | "run" }` ou `null`.

- [ ] **Passo 1: escrever os testes que falham**

Seguir o padrão dos testes vizinhos: `Studio::with_file(None, None)`, `set_document(Document::from_svg(svg, "t", None).unwrap())`, `replan()`, `run_tool`, o auxiliar `ok(r) -> Value` (falha se a ferramenta falhou e devolve o JSON) e `let at = |s: &Studio, n: &str| s.names.iter().position(|x| x == n).unwrap();`.

```rust
/// Dois quadrados de 20 mm da mesma cor: "a" à esquerda e "b" à direita, 30 mm entre eles.
const TWO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="50mm" viewBox="0 0 100 50">
    <rect id="a" x="0" y="15" width="20" height="20" fill="#336699"/>
    <rect id="b" x="50" y="15" width="20" height="20" fill="#336699"/>
</svg>"##;

fn studio_with(svg: &str) -> Studio {
    let mut s = Studio::with_file(None, None);
    s.set_document(zigzag::document::Document::from_svg(svg, "t", None).unwrap());
    s.replan();
    s
}

#[test]
fn set_object_end_mm_snaps_to_the_outline() {
    let mut s = studio_with(TWO);
    let at = |s: &Studio, n: &str| s.names.iter().position(|x| x == n).unwrap();
    // Um ponto fora do contorno de "a": gravado como o ponto do contorno mais perto dele.
    let r = s.run_tool("set_object", &json!({ "object": "a", "end_mm": [-12.0, 0.0] }));
    assert!(!r.is_error, "{r:?}");
    let sh = &s.doc.shapes[at(&s, "a")];
    assert_eq!(sh.params.end, zigzag::design::outline_param(&sh.geometry, P::new(-120.0, 0.0)));
    let v = ok(s.run_tool("get_design", &json!({})));
    assert!(v["objects"][at(&s, "a")]["end_mm"].is_array());
    let r = s.run_tool("set_object", &json!({ "object": "a", "end_mm": null }));
    assert!(!r.is_error);
    assert_eq!(s.doc.shapes[at(&s, "a")].params.end, None);
}

#[test]
fn add_text_links_by_default_and_edit_text_changes_it() {
    let mut s = Studio::with_file(None, None);
    ok(s.run_tool("add_text", &json!({ "text": "Elisa" })));
    s.replan();
    let i = (0..s.doc.shapes.len()).find(|&k| s.doc.is_lettering(k)).unwrap();
    assert_eq!(s.doc.shapes[i].params.link, Some(zigzag::params::DEFAULT_LINK));
    let v = ok(s.run_tool("get_design", &json!({})));
    assert_eq!(v["objects"][i]["link"]["by"], "jump");
    s.run_tool("edit_text", &json!({ "object": i, "link_gap_mm": 2.5, "link": "run" }));
    assert_eq!(s.doc.shapes[i].params.link, Some((2.5, zigzag::params::Join::Run)));
    s.run_tool("edit_text", &json!({ "object": i, "letters": [{ "letter": 0, "after": "trim" }] }));
    assert_eq!(s.doc.shapes[i].params.letters, Some(vec![(0, zigzag::params::Link::Trim)]));
    s.run_tool("edit_text", &json!({ "object": i, "link_gap_mm": null }));
    assert_eq!(s.doc.shapes[i].params.link, None);
    let bad = s.run_tool("edit_text", &json!({ "object": i, "link": "hop" }));
    assert!(bad.is_error);
}

#[test]
fn get_cuts_lists_jumps_and_exits() {
    let mut s = studio_with(TWO);
    ok(s.run_tool("set_object", &json!({ "object": "a", "join": "jump" })));
    s.replan();
    let v = ok(s.run_tool("get_cuts", &json!({})));
    assert!(v["links"].as_array().unwrap().iter().any(|l| l["how"] == "jump" && l["after"] == "a" && l["begins_on"] == "b"));
    let exit = &v["exits"].as_array().unwrap()[0];
    assert!(exit["miss_mm"].as_f64().unwrap() <= 1.5);
}
```

- [ ] **Passo 2: rodar e ver falhar**

Run: `cargo test --features gui --bin zigzag-studio tools::tests::set_object_end_mm tools::tests::add_text_links tools::tests::get_cuts_lists`
Expected: FAIL (campos desconhecidos)

- [ ] **Passo 3: implementar os campos de entrada**

`start_mm`/`end_mm`: mesmo formato e limites de um ponto de `route_mm`. `add_text`: os campos de ligação se aplicam ao texto criado depois de `add_lettering`; sem eles, fica o padrão. `edit_text`: aplica depois de `update_lettering`. Mensagens de erro no estilo das existentes (`"link is \"jump\" or \"run\""`). Os campos novos não marcam `agent_set`.

- [ ] **Passo 4: implementar as saídas de `get_cuts` e `get_design`**

`links`: as fronteiras de corrida sem corte (`r > 0` e `!trim_before`, `how: "jump"`) e as entradas de `design.travels` entre objetos diferentes ou entre letras diferentes de um texto (`TravelHow::Open` → `"run"`, `Routed` → `"routed"`, os demais → `"hidden"`). A letra vem de `letter_at(&doc.letter_places(i, &[]), ponto)`. `exits`: de `design.exits`, `miss_mm = wanted.dist(reached) / 10`. Acrescentar ao `note` de `get_cuts` uma frase sobre os dois arrays.

- [ ] **Passo 5: atualizar descrições e instruções**

- Instruções do agente (início de `tools.rs`): "Between objects joined by a jump or a run, and between the letters of a text, ZigZag puts the exit and the entry at the nearest points by itself: don't work them out; to choose where a piece starts or ends, give start_mm or end_mm."
- `set_object`: `end` e `join` dizem que, com `join`, a saída e a entrada do seguinte ficam nos pontos mais próximos, salvo `end`/`start` marcados; descrições de `start_mm`/`end_mm`.
- `add_text`: "New text links its letters: a jump between letters up to 3 mm apart, at their nearest points, a cut past that (link_gap_mm, link)."
- `get_cuts`: menciona `links` e `exits`.

- [ ] **Passo 6: rodar os testes e a suíte do estúdio**

Run: `cargo test --features gui --bin zigzag-studio`
Expected: PASS

- [ ] **Passo 7: commit**

```bash
git add src/studio/tools.rs
git commit -m "Let the agent set exits in mm and text links, and see links and exits"
```

---

### Tarefa 7: a tela, as traduções e o CHANGELOG

**Arquivos:**
- Modificar: `src/studio/dock.rs` (linha Connect do painel Stitch, linhas 6160-6190; nova linha para texto logo abaixo)
- Modificar: `po/*.po`, `po/zigzag.pot`, `po/english-only.txt` (gerados e traduzidos)
- Modificar: `CHANGELOG.md`
- Teste: `src/studio/dock.rs`, módulo `tests`

**Interfaces:**
- Consome: `Params::link`, `DEFAULT_LINK` (Tarefa 3).

- [ ] **Passo 1: escrever o teste que falha**

Montado como `a_trim_or_stop_set_on_a_row_is_in_the_plan_and_the_counts_and_undone_in_a_step` (linha 7386): mesmo `Harness::builder()` de 1400 × 1000, `Studio::with_file(None, None)`, `run_steps`. O auxiliar `choose` repete o `pick` local daquele teste: clica no controle de rótulo `place` e depois na opção `what`.

```rust
#[test]
fn a_texts_letter_link_is_set_in_the_stitch_panel() {
    use egui_kittest::kittest::Queryable;
    let mut h = Harness::builder()
        .with_size(Vec2::new(1400.0, 1000.0))
        .build_ui_state(|ui, s: &mut Studio| s.frame(ui), Studio::with_file(None, None));
    let spec = zigzag::document::TextSpec { text: "Elisa".into(), ..Default::default() };
    // (add_lettering seleciona o texto criado; o painel Stitch é o dele.)
    let text = h.state_mut().add_lettering(&spec, (0.0, 0.0)).unwrap();
    h.state_mut().replan();
    h.run_steps(4);
    assert_eq!(h.state().doc.shapes[text].params.link, Some(zigzag::params::DEFAULT_LINK));
    fn choose(h: &mut Harness<'_, Studio>, place: &str, what: &str) {
        use egui_kittest::kittest::NodeT;
        h.query_all_by_label(place).next().unwrap().click();
        h.run_steps(4);
        h.query_all_by_label(what)
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .unwrap()
            .click();
        h.run_steps(4);
    }
    choose(&mut h, "Link Letters", "Off");
    assert_eq!(h.state().doc.shapes[text].params.link, None);
    choose(&mut h, "Link Letters", "Run");
    assert_eq!(h.state().doc.shapes[text].params.link.map(|l| l.1), Some(zigzag::params::Join::Run));
}
```

Se o rótulo "Off" ou "Run" coincidir com outro botão visível (a linha Connect também tem "Run"), filtrar pela opção que aparece depois de abrir a ComboBox, como o `pick` daquele teste faz com "The bar's, not the Stitch panel's box".

- [ ] **Passo 2: rodar e ver falhar**

Run: `cargo test --features gui --bin zigzag-studio dock::tests::a_texts_letter_link`
Expected: FAIL (a linha não existe)

- [ ] **Passo 3: implementar a linha e as dicas**

Só para `self.doc.is_lettering(i)`: uma linha "Link Letters" com uma ComboBox (Off, Jump, Run) e, quando ligada, um campo em mm (0,5 a 20; ao ligar, começa em `DEFAULT_LINK.0`), gravando `pr.link`. Dicas: "Off": "Each letter is left to the planner: cut, unless a hidden way is found"; "Jump": "Letters up to this far apart are joined by a jump from the nearest points; farther ones are cut"; "Run": o mesmo com "sewn straight across". Nas dicas de Jump e Run da linha Connect, acrescentar que a ligação sai do ponto mais próximo. Todo texto com `tr()`. As linhas de letras do painel Sequence já mostram, em cinza, o que o plano decidiu entre as letras (`letter_visits` lê o plano), então as ligações automáticas aparecem nelas sem mudança.

- [ ] **Passo 4: gerar e traduzir as strings**

Run: `ZIGZAG_UPDATE_PO=1 cargo test --features gui --bin zigzag-studio language::`
Depois traduzir as strings novas, vazias, nos 12 arquivos `po/*.po`, seguindo os glossários de `po/README.md` (em `pt_BR.po`: "Ligar letras", "Desligado", "Salto", "Corrido").

Run: `cargo test --features gui --bin zigzag-studio language::`
Expected: PASS (inclusive os testes de texto cortado no idioma de teste `qps`)

- [ ] **Passo 5: CHANGELOG**

Uma seção `## Unreleased` no topo de `CHANGELOG.md`, no estilo das entradas existentes, cobrindo: a saída honrada em preenchimento e satin; `join` pelos pontos mais próximos; a ligação de letras (padrão em textos novos, 3 mm, salto); `route_mm` girando com o objeto; e o que o agente ganhou.

- [ ] **Passo 6: rodar tudo**

Run: `cargo test --lib` e `cargo test --features gui --bin zigzag-studio`
Expected: PASS

- [ ] **Passo 7: commit**

```bash
git add src/studio/dock.rs po CHANGELOG.md
git commit -m "Add the Link Letters setting to the Stitch panel"
```
