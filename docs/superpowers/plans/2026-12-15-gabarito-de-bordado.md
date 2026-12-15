# Gabarito de bordado — plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** File › Print Template… e `export` com `format: "pdf"` gravam um PDF 1:1 com a linha externa do bordado (contorno ou retângulo, folga ajustável, quinas arredondadas), a cruz no centro do bordado e réguas com a medida em mm inteiros.

**Architecture:** `formats/pdf.rs` define a folha como primitivas em mm (`Sheet`/`Mark`) e a escreve como PDF à mão. `formats/template.rs` calcula a linha externa a partir dos pontos do `Design` e monta a `Sheet` (réguas, cruz, cabeçalho, regra de encaixe). A janela do estúdio e o `export` do agente só chamam `template::sheet` + `pdf::write`; o preview da janela desenha a mesma `Sheet` com o `egui::Painter`.

**Tech Stack:** Rust, egui/eframe (estúdio), `i_overlay` via `crate::boolean`, testes com `cargo test` e `egui_kittest`.

**Spec:** `docs/superpowers/specs/2026-12-15-gabarito-de-bordado-design.md`

## Global Constraints

- Sem dependência nova no `Cargo.toml`.
- Unidades internas em mm (`crate::geom::P`, `Polyline`); no PDF, 1 mm = 72/25,4 pt; y do documento para baixo, y do PDF para cima.
- Folga: padrão **2 mm**, faixa **0–10 mm**. Raio das quinas: **2 mm**. Margem do papel: **10 mm**. Papel padrão **A4** (210×297 mm); opção **Letter** (215,9×279,4 mm).
- A cruz fica no centro de `Design::bounds()` (centro do bordado), nunca na origem.
- Réguas com o comprimento exato de `bounds` (sem folga), traço a cada 1 mm, maior a cada 10 mm, rótulo `format!("{} mm", v.round() as i64)`.
- Código, comentários e textos da interface em inglês; textos novos da interface por `tr()`/`tr!()`; rótulos da coluna de opções com até ~10 caracteres.
- Builds e testes um de cada vez, com `-j 4` e `--test-threads 4` (este PC trava com builds paralelos).
- Commits com `git -c user.name=artapo -c user.email=artapo@users.noreply.github.com commit …`, terminando com `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Sem push.

## Review Focus

1. **Bordado vazio ou sem plano atual**: a janela e o `export` recusam com mensagem ("nothing to print"/plano desatualizado), sem PDF vazio nem pânico. → teste na Task 3 (`sheet` de `Design` vazio é `Err`) e na Task 5.
2. **Nome do documento com acentos, parênteses ou barra invertida** (`Camisa (Zoë)\1`): o PDF continua válido e o texto sai legível. → teste na Task 1.
3. **Bordado de uma parte só muito fina** (um texto em ponto corrido, um ponto isolado): o contorno ainda envolve tudo a pelo menos a folga. → teste na Task 2.
4. **Folga 0**: contorno e retângulo encostam nos pontos, sem anel degenerado nem pânico. → teste na Task 2.
5. **Bordado exatamente no limite do papel** (o bloco cabe só sem uma régua): a régua certa sai e o resto continua dentro da área útil. → teste na Task 3.

---

### Task 1: Folha e escritor de PDF

**Files:**
- Create: `src/formats/pdf.rs`
- Modify: `src/formats/mod.rs` (adicionar `pub mod pdf;`)

**Interfaces:**
- Produces:
  ```rust
  pub enum Align { Left, Center, Right }
  pub enum Mark {
      /// Linha aberta ou fechada. gray 0.0 = preto, 1.0 = branco.
      Line { pts: Vec<P>, closed: bool, width_mm: f64, gray: f64, dash_mm: Option<f64> },
      /// Área preenchida (regra par-ímpar).
      Fill { rings: Vec<Polyline>, gray: f64 },
      /// Texto horizontal em Helvetica; `at` é a linha de base.
      Text { at: P, size_pt: f64, align: Align, text: String },
  }
  /// Uma página; coordenadas em mm a partir do canto superior esquerdo, y para baixo.
  pub struct Sheet { pub width_mm: f64, pub height_mm: f64, pub marks: Vec<Mark> }
  pub fn write(sheet: &Sheet) -> Vec<u8>;
  /// Largura aproximada do texto em mm (para alinhar e para o preview).
  pub fn text_width_mm(text: &str, size_pt: f64) -> f64;
  ```

- [ ] **Step 1: Testes que falham** (em `#[cfg(test)] mod tests` no próprio arquivo)
  - `starts_and_ends_like_a_pdf`: `write` de uma `Sheet` A4 com uma `Line` começa com `b"%PDF-1.4"` e termina com `b"%%EOF\n"`.
  - `xref_offsets_point_at_their_objects`: para cada entrada `n` da tabela `xref`, os bytes no offset começam com `format!("{n} 0 obj")`; `startxref` aponta para `b"xref"`.
  - `media_box_is_the_paper_in_points`: A4 contém `/MediaBox [0 0 595.28 841.89]`; uma folha 297×210 contém `/MediaBox [0 0 841.89 595.28]`.
  - `text_is_escaped_and_latin1`: o texto `Camisa (Zoë)\1 ✓` aparece no stream como `(Camisa \(Zo\353\)\\1 ?)` (WinAnsi: `ë` = 0xEB, escrito em octal; fora do Latin-1 vira `?`); a fonte declara `/Encoding /WinAnsiEncoding`.
  - `y_is_flipped`: uma `Line` de (10,10) a (20,10) mm numa folha de 297 mm de altura gera `28.35 813.54 m` e `56.69 813.54 l` (2 casas decimais).

- [ ] **Step 2: Rodar e ver falhar**
  Run: `cargo test --lib formats::pdf -j 4 -- --test-threads 4`
  Expected: erro de compilação (módulo não existe).

- [ ] **Step 3: Implementar `pdf.rs`**
  Objetos: 1 Catalog, 2 Pages, 3 Page (`/MediaBox`, `/Resources << /Font << /F1 4 0 R >> >>`, `/Contents 5 0 R`), 4 Font (`/Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding`), 5 stream sem compressão com `/Length` exato. Números com 2 casas. `Line`: `w`, `[d] 0 d` ou `[] 0 d`, `g`/`G`, `m … l … (h) S`. `Fill`: todos os anéis num caminho, `f*`. `Text`: `BT /F1 s Tf x y Td (…) Tj ET`, com x deslocado por `text_width_mm` conforme `Align`. `text_width_mm`: 0,5 × tamanho por caractere (média da Helvetica) basta.

- [ ] **Step 4: Rodar e ver passar** — mesmo comando, todos PASS.

- [ ] **Step 5: Commit** — `git add src/formats/pdf.rs src/formats/mod.rs`; mensagem `Hand-written PDF for a one-page sheet`.

---

### Task 2: Linha externa do bordado

**Files:**
- Create: `src/formats/template.rs` (geometria; a montagem da folha vem na Task 3)
- Modify: `src/boolean.rs` (uma função), `src/formats/mod.rs` (`pub mod template;`)

**Interfaces:**
- Consumes: `boolean::{brush_area, union, parts, simplify_rings}`, `Design::bounds()`, `Design::{blocks, bridges, blends, routes}`.
- Produces:
  ```rust
  // boolean.rs
  /// Como `offset`, mas com junções redondas (arcos em passos de `ARC` mm).
  pub fn offset_round(rings: &[Polyline], r: FillRule, d: f64) -> Vec<Polyline>;

  // template.rs
  pub const MARGIN_DEFAULT_MM: f64 = 2.0;
  pub const MARGIN_MAX_MM: f64 = 10.0;
  pub const CORNER_MM: f64 = 2.0;
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
  pub enum Outline { #[default] Contour, Rectangle }
  /// A área coberta pela linha: cada run, cada travessia visível (bridges,
  /// blends, routes), com 0,4 mm de largura e pontas redondas, unida.
  /// Calculada uma vez por desenho (a janela guarda o resultado).
  pub fn stitch_area(d: &Design) -> Vec<Polyline>;
  /// Só os anéis externos (sem furos), em mm.
  pub fn outline(area: &[Polyline], bounds: Bounds, shape: Outline, margin_mm: f64) -> Vec<Polyline>;
  ```

- [ ] **Step 1: Testes que falham** (em `template.rs`; um `Design` de teste montado à mão com `Block { color, runs: vec![Run { pts, trim_before }] }`)
  - `contour_keeps_the_margin_from_every_stitch`: para folga 2 e um desenho em L (dois runs), todo ponto de todo run fica dentro do contorno e a distância de cada ponto até a linha é ≥ 2 − 0,05 mm.
  - `a_lone_stitch_and_a_thin_run_are_inside`: um run de um ponto só e um run reto de 30 mm ficam dentro do contorno com folga 1.
  - `holes_are_dropped`: um anel quadrado de pontos 40×40 mm gera um contorno de **um** anel só.
  - `rectangle_is_bounds_plus_margin_with_round_corners`: com folga 3, a caixa do anel é `bounds` ± 3 (±0,01), e o ponto do canto (`bounds.max + (3,3)`) fica **fora** do anel, a ≈ 2·(√2−1) mm do arco.
  - `concave_corners_are_rounded`: no desenho em L com folga 2, nenhum vértice do contorno tem um ângulo interno > 180° com raio < 2 mm. Verificar pelo teste prático: o anel contém um disco de raio 2 encostado no canto interno (um ponto 0,5 mm para dentro da quina reta do L, do lado de fora da folga, está **dentro** do contorno).
  - `margin_zero_hugs_the_stitches`: com folga 0, contorno e retângulo não estão vazios e a caixa deles fica a ≤ 0,3 mm de `bounds`.

- [ ] **Step 2: Rodar e ver falhar**
  Run: `cargo test --lib formats::template -j 4 -- --test-threads 4`

- [ ] **Step 3: Implementar**
  - `offset_round`: igual a `offset`, com `LineJoin::Round(0.2)`.
  - `stitch_area`: `brush_area(&run.pts, 0.4)` para cada run e cada travessia; `union` de tudo (`FillRule::NonZero`).
  - `outline`, contorno: `g = offset_round(area, margin)`; arredondar as côncavas por fechamento: `offset_round(&offset_round(&g, EvenOdd, CORNER_MM), EvenOdd, -CORNER_MM)`; ficar com o primeiro anel de cada item de `parts(…)`; `simplify_rings(…, 0.05)`. As quinas convexas saem com raio = folga + 0,2 mm (as junções redondas da dilatação). *(Confirmado pelo usuário: abaixo de ~1,8 mm de folga as convexas ficam com esse raio menor. Arredondá-las a 2 mm exigiria invadir a folga ou afastar a linha inteira; ver nota final.)*
  - `outline`, retângulo: `bounds` ± folga, cantos em arco de `CORNER_MM` (polilinha com passo de 0,2 mm). Com folga 0, o mesmo.

- [ ] **Step 4: Rodar e ver passar.**

- [ ] **Step 5: Commit** — `Template outline: contour or rectangle around the stitches`.

---

### Task 3: Montagem da folha

**Files:**
- Modify: `src/formats/template.rs`

**Interfaces:**
- Consumes: Task 1 (`Sheet`, `Mark`, `Align`), Task 2 (`outline`, `Outline`, constantes).
- Produces:
  ```rust
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
  pub enum Paper { #[default] A4, Letter }
  impl Paper { pub fn size_mm(self) -> (f64, f64); pub fn name(self) -> &'static str /* "A4" | "Letter" */ }
  /// header e footer vêm prontos de quem chama: o estúdio passa os textos
  /// traduzidos (tr!), o agente passa em inglês (ver `default_header`).
  pub struct TemplateOptions { pub shape: Outline, pub margin_mm: f64, pub paper: Paper, pub header: String, pub footer: String }
  /// "{title} · {w} × {h} mm · margin {m} mm · {contour|rectangle}" e
  /// "Print at actual size (100%). Check the scale on the rulers."
  pub fn default_labels(title: &str, bounds: Bounds, shape: Outline, margin_mm: f64) -> (String, String);
  #[derive(Debug, PartialEq)]
  pub enum SheetError { Empty, MarginOutOfRange, DoesNotFit { paper: Paper, fits: Option<Paper> } }
  impl std::fmt::Display for SheetError; impl std::error::Error for SheetError;
  /// `area` vem de `stitch_area` (a janela a guarda; o export chama na hora).
  pub fn sheet(area: &[Polyline], bounds: Bounds, o: &TemplateOptions) -> Result<Sheet, SheetError>;
  /// Atalho para quem não guarda a área: stitch_area + sheet + pdf::write.
  pub fn pdf(d: &Design, o: &TemplateOptions) -> Result<Vec<u8>, SheetError>;
  ```
- Mensagens do `Display` (em inglês, sem `tr`, porque o agente lê também): `Empty` → "nothing to print: the design has no stitches"; `MarginOutOfRange` → "margin_mm must be between 0 and 10"; `DoesNotFit` → "doesn't fit on {paper}" + ", use {fits}" ou "even without a ruler".

- [ ] **Step 1: Testes que falham**
  - `cross_is_at_the_embroidery_center`: com o desenho deslocado da origem (bounds 30..118 × 40..102), as duas linhas tracejadas/contínuas da cruz se cruzam no centro de `bounds` transformado para a folha, e passam além da linha externa (cada extremo a ≥ 5 mm fora da caixa da linha externa).
  - `rulers_have_the_rounded_size`: com bounds de 87,9×61,6 mm, a folha tem os textos `"88 mm"` e `"62 mm"`, e a régua horizontal (a `Line` mais longa acima do desenho) mede 87,9 ± 0,01 mm.
  - `header_and_footer_are_placed`: os `Text` com `o.header` e `o.footer` ficam dentro da folha, acima e abaixo do bloco; `default_labels("Rose", 87,9×61,6, Contour, 2.0)` dá `("Rose · 88 × 62 mm · margin 2 mm · contour", "Print at actual size (100%). Check the scale on the rulers.")`.
  - `wide_design_turns_the_page`: 250×60 mm em A4 dá uma folha 297×210.
  - `tight_side_loses_its_ruler`: um desenho cuja largura só cabe sem a régua vertical não tem `"… mm"` vertical, e todas as marcas ficam dentro de 10 mm da borda.
  - `too_big_says_which_paper`: 200×280 mm em A4 dá `DoesNotFit { paper: A4, fits: None }`; um tamanho que só cabe em Letter dá `fits: Some(Letter)`.
  - `empty_design_is_refused`: `sheet(&[], Bounds::empty(), …)` é `Err(SheetError::Empty)`; folga 11 dá `MarginOutOfRange`.

- [ ] **Step 2: Rodar e ver falhar** — `cargo test --lib formats::template -j 4 -- --test-threads 4`.

- [ ] **Step 3: Implementar `sheet`**
  Ordem: validar → montar o bloco (linha externa; cruz com braços que passam 8 mm da caixa da linha externa e setas nas pontas; régua horizontal 6 mm acima e vertical 6 mm à esquerda da caixa da linha externa, traços de 1,5 mm e de 3 mm a cada 10, rótulo na ponta) → regra de encaixe (paisagem se o bloco é mais largo que alto; senão cabe, tirar a régua do lado apertado; senão `DoesNotFit`, testando o outro papel para preencher `fits`) → centralizar na área útil → cabeçalho no topo e rodapé embaixo. A silhueta é `Mark::Fill { rings: area transformada, gray: 0.85 }`, desenhada antes da linha externa. Linha externa `width_mm: 0.3`, preta; cruz `0.2`, preta.

- [ ] **Step 4: Rodar e ver passar.**

- [ ] **Step 5: Commit** — `Template sheet: outline, center cross, rulers and the fit rule`.

---

### Task 4: Janela Print Template no estúdio

**Files:**
- Create: `src/studio/template_ui.rs`
- Modify: `src/studio/main.rs` (registrar o módulo como os outros), `src/studio/app.rs` (campo `pub(crate) template: Option<crate::template_ui::TemplateUi>` e `self.template_window(&ctx);` ao lado de `self.trace_window(&ctx);`), `src/studio/commands.rs` (`Action::PrintTemplate`, item `"Print Template…"` logo abaixo de `Print Worksheet…`, sem atalho, habilitado igual a `PrintWorksheet`), `src/studio/teach.rs:437` (incluir `PrintTemplate` onde está `PrintWorksheet`), `src/studio/file_dialog.rs` (`Then::Template`), `src/studio/settings.rs` (`Prefs`: `template_margin_mm: f64` padrão 2.0, `template_paper` padrão A4, guardados do mesmo jeito que os outros campos de `Prefs`), `src/studio/guide.rs:109` (uma frase sobre File › Print Template…).

**Interfaces:**
- Consumes: Task 3 (`stitch_area`, `sheet`, `TemplateOptions`, `Paper`, `Outline`, `SheetError`), Task 1 (`pdf::write`, `Sheet`, `Mark`).
- Produces: `Studio::open_template(&mut self)` (chamado por `Action::PrintTemplate`), `Studio::template_window(&mut self, ctx: &egui::Context)`.

- [ ] **Step 1: Teste que falha** (kittest, no estilo dos testes de `rotate.rs`)
  - `print_template_shows_the_sheet_and_saves_a_pdf`: com um desenho de um quadrado, `Action::PrintTemplate` abre a janela; ela mostra "Contour" marcado, folga `2`, papel `A4` e o botão "Save PDF…" habilitado; trocar para "Rectangle" muda `state().template.shape`; chamar o caminho de gravação com um path temporário (`Then::Template` → `file_chosen`) grava um arquivo que começa com `%PDF-`; `prefs.template_margin_mm` fica com o valor escolhido.
  - `print_template_says_when_it_does_not_fit`: um desenho de 250×280 mm deixa "Save PDF…" desabilitado e mostra o aviso.

- [ ] **Step 2: Rodar e ver falhar**
  Run (PowerShell, com `$env:PATH = "C:\Program Files\Git\usr\bin;" + $env:PATH`): `cargo test --features gui --bin zigzag-studio print_template -j 4 -- --test-threads 4`

- [ ] **Step 3: Implementar**
  - `open_template`: `require_plan()` (erro → status, como `print_worksheet`); montar `header`/`footer` com `tr!` (mesmo conteúdo de `default_labels`); guardar em `TemplateUi` a `stitch_area` e o `bounds` do desenho atual, `shape: Contour`, folga e papel das `Prefs`.
  - Janela no molde da Trace Image (`trace_ui.rs:633`): título `tr("Print Template")`, não redimensionável, `pivot(CENTER_TOP)`, `default_pos` no meio, abaixo da barra. À esquerda, preview de 380×300 desenhando a `Sheet` com o `Painter`: papel branco escalado para caber, `Line` → `line_segment`/`Shape::line` (o tracejado pode sair contínuo no preview), `Fill` → polígonos, `Text` → `painter.text`. À direita: `theme::segmented` "Shape" (Contour | Rectangle), `DragValue` "Margin" 0..=10 com sufixo " mm" e passo 0,5, segmented "Paper" (A4 | Letter), aviso em `p.error` quando `sheet` dá `Err`.
  - Recalcular a `Sheet` só quando uma opção muda (guardar a última).
  - "Save PDF…": `file_dialog(Request::save().filter("PDF", &["pdf"]).file_name(format!("{name}-template.pdf")).directory(self.export_dir()), Then::Template)`. Em `file_taken`, `Then::Template` grava com `zigzag::safe_write::write`, abre com `crate::sew::open_url`, fecha a janela e escreve no status `tr!("Saved the template to {file}", …)` ou `tr!("Couldn't save the template: {error}", …)`. `Then::Template` não marca o documento como alterado (como `Then::Export`).
  - "Cancel" e o X fecham.

- [ ] **Step 4: Rodar e ver passar.** Compare as falhas com a linha de base do Windows (só valem os nomes novos).

- [ ] **Step 5: Commit** — `File › Print Template: a sheet to place the hoop by`.

---

### Task 5: Gabarito pelo agente (`export` com `format: "pdf"`)

**Files:**
- Modify: `src/studio/tools.rs` (schema e descrição do `export` em ~803; tratamento em ~2136), `src/studio/app.rs` (`export_to`: ramo `"pdf"`)

**Interfaces:**
- Consumes: Task 3 (`template::pdf`, `TemplateOptions`, `Outline`, `Paper`, `MARGIN_*`).
- Produces: `export` aceita `format: "pdf"` (também deduzido de um path `.pdf`) e os argumentos opcionais `outline` (`"contour"`|`"rectangle"`), `margin_mm` (número 0–10), `paper` (`"a4"`|`"letter"`).

- [ ] **Step 1: Testes que falham** (em `tools.rs`, onde estão os testes do `export`)
  - `export_pdf_writes_a_template`: `export {path: <tmp>/t.pdf}` grava um arquivo que começa com `%PDF-`; a resposta contém o path, `"mm"`, `"margin 2 mm"` e `"contour"`.
  - `export_pdf_takes_its_options`: `outline: "rectangle", margin_mm: 4, paper: "letter"` aparecem na resposta.
  - `export_pdf_refuses_bad_input`: `margin_mm: 11` → erro com "between 0 and 10"; `format: "pdf"` com path `t.png` → erro de extensão (a regra que já existe); `outline: "circle"` → erro.

- [ ] **Step 2: Rodar e ver falhar** — `cargo test --features gui --bin zigzag-studio export_pdf -j 4 -- --test-threads 4` (mesmo PATH da Task 4).

- [ ] **Step 3: Implementar**
  - Incluir `"pdf"` no `enum` de `format` e nos dois lugares que mapeiam extensão → formato (`named` e `same`, hoje `(e == "html").then_some("html")`).
  - Ler e validar `outline`/`margin_mm`/`paper` (padrões: contour, 2, a4); em `export_to`, `"pdf"` → `template::pdf(&self.ed.design, &opts)` → `safe_write::write`. `header`/`footer` de `default_labels` com o nome do documento.
  - Resposta: `"Wrote {path}: a template {w} × {h} mm, {outline}, margin {m} mm, {paper}. Print it at actual size (100%)."`
  - Descrição da ferramenta: acrescentar "Or pdf: a printable template at actual size to place the hoop by: a line around the embroidery (contour or rectangle, margin_mm 0–10, default 2) and a cross at its center to line up with the hoop's marks; outline, margin_mm and paper (a4, letter) apply to it."
  - Os argumentos novos ficam nas `properties` do schema, cada um com a sua `description` curta.

- [ ] **Step 4: Rodar e ver passar.**

- [ ] **Step 5: Commit** — `Agents can export the template as a PDF`.

---

### Task 6: Traduções e verificação final

**Files:**
- Modify: `po/*.po` (os textos novos das Tasks 4 e 5), `CHANGELOG.md` (uma linha em "Unreleased", no estilo das outras)

- [ ] **Step 1:** Regenerar os `po` numa worktree com `core.autocrlf=false` (o procedimento da linha de base do Windows), traduzir os textos novos em todos os idiomas e conferir que `each_translation_fits` não ganha falhas novas.
- [ ] **Step 2:** `cargo clippy --features gui -j 4` sem avisos novos; `cargo test --lib -j 4 -- --test-threads 4` passando; os testes do estúdio sem falhas além da linha de base.
- [ ] **Step 3:** Abrir o estúdio, gerar o gabarito de um bordado real, imprimir em tamanho real e medir a régua com uma régua física (±0,5 mm).
- [ ] **Step 4: Commit** — `Template: translations and changelog`.

---

## Quinas convexas com folga pequena (confirmado pelo usuário em 2026-12-15)

Com folga **abaixo de ~1,8 mm**, as quinas **convexas** do contorno ficam com raio igual a folga + 0,2 mm, menor que 2 mm. Arredondá-las a 2 mm faria a linha entrar na folga ou afastaria o contorno inteiro. As quinas côncavas e o retângulo ficam sempre com 2 mm.
