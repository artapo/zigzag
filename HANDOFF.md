# Continuação: revisão dos PRs #70 e #71 (simpsoka/zigzag)

> Arquivo de passagem de trabalho. **Apague antes de levar qualquer commit para o branch de um PR.**
> Estado em 2026-12-04. O mesmo arquivo está nos dois branches WIP.

## Branches no seu fork (origin = artapo/zigzag)

| Branch WIP | Parte de | Para onde vai | Conteúdo |
|---|---|---|---|
| `wip/linked-letters-review` | `contrib/linked-letters` (PR #71, d285cab) | PR #71 | correções dos pontos 1, 3 e 5 da revisão |
| `wip/letter-columns-speed` | `contrib/letter-columns` (PR #70, 89c7874) | PR #70 | otimização de tempo, mesmos pontos de saída |

Os branches dos PRs **não foram alterados**: nada foi enviado a eles.

Para continuar em outra máquina:

```bash
git fetch origin
git worktree add ../zigzag-wt/pr71 -b wip/linked-letters-review origin/wip/linked-letters-review
git worktree add ../zigzag-wt/pr70 -b wip/letter-columns-speed origin/wip/letter-columns-speed
```

## PR #70: colunas de satin (comentário do Simpsoka)

**O que ele pediu:**
- Cortar o tempo do primeiro plano. Ele mediu até +38% num texto de quatro linhas em 15 mm.
- O texto do PR diz "nada piora", e isso é forte demais. Quatro letras pioram num critério isolado:
  - TNR bold "4" em 15 mm: seams 5→9 e crowded 2→15;
  - Arial bold "r" (15 mm) e Montserrat bold "r" (8 mm): lean 9→17 e 3→14;
  - TNR bold "M": vira 4 colunas, com 2 pontos fora da forma.

**Feito (commit `c4c3534`, só `src/stitch/columns.rs`).** Os pontos saem iguais, bit a bit, aos do 89c7874. Isso foi conferido de duas formas:
- 11 fontes × texto de 4 linhas;
- 66 caracteres × 23 fontes × 8 e 15 mm.

As mudanças:
1. `split` e `stemmed` param cedo quando as colunas já estão no esquadro (lean e worst < `SQUARER`).
2. `stemmed` reaproveita o `Seen` do `split`; só refaz as peças com corte de ponta única (o cache `narrow`).
3. `Cells`: a grade bare-cloth é montada uma vez por componente, e o teste "bem dentro da forma" roda uma vez por célula.
4. `one_stroke` e `clearly_better`: os testes baratos vêm primeiro e as medidas caras rodam só para quem passa. Os pontos do satin são gerados uma vez.

**Primeiro plano em ms** (sem cache, profile `trial`, maior de 3 execuções):

| Fonte | main | PR antes | PR agora |
|---|---|---|---|
| Fredoka | 584 | 804 | 579 |
| Righteous | 345 | 475 | 326 |
| Arial | 307 | 533 | 296 |
| Arial bold | 440 | 646 | 329 |
| Oswald | 312 | 519 | 323 |
| Times New Roman | 664 | 1234 | 778 |
| Georgia | 620 | 1073 | 758 |
| Verdana | 277 | 528 | 330 |
| Bebas Neue | 276 | 450 | 271 |
| Graduate | 519 | 935 | 623 |
| Staatliches | 365 | 540 | 393 |

`cargo test --lib`: 593 passaram.

**Falta:**
- TNR, Georgia, Graduate e Verdana ainda ficam de 17% a 22% acima do main. Os próximos candidatos (medir com timers antes):
  - `cat::columns` e `flat_ends` em `one_stroke`, que rodam em todo componente cortado;
  - o laço que pinta as células costuradas em `Cells::by`.
- Reescrever o texto do PR: trocar "nada piora" por "nenhuma letra passa de limpa a defeituosa" e citar as quatro letras acima.
- Trocar o título do commit WIP antes do push para o PR: hoje diz "unbuilt, unverified", mas já foi compilado e verificado.
- O bench está em `tests/zz_bench_plan.rs`, só neste branch e não vai para o PR. Os testes `bench` e `letters` imprimem o tempo e o hash dos pontos:
  ```bash
  CARGO_TARGET_DIR=<target próprio> ZIGZAG_FONT_DIR=<repo>/fonts RUNS=3 \
    cargo test -j 4 --profile trial --test zz_bench_plan -- --ignored --nocapture
  ```

## PR #71: letras ligadas (comentário do Simpsoka, 5 pontos)

| # | Pedido | Estado |
|---|---|---|
| 1 | Run/Jump marcado à mão numa letra voltou a cortar; 2 testes do studio falham no macOS | **feito** (`ad20c30`) |
| 2 | Designs com `join` ou início/fim manual mudam, e alguns ganham trims (79→80, 77→79) | **feito** (2026-12-05, só neste branch) |
| 3 | Editar o texto ligado é lento (~1 s por tecla; 10 s em fonte serifada) | **feito** (`7de9719`) |
| 4 | Dividir em 3 PRs: (a) marcas de tesoura e pontos vermelhos/verdes; (b) pontos de saída e joins pelo ponto mais próximo; (c) letras ligadas | **falta** (decidido: no fim) |
| 5 | Link Letters no painel Text, sem botão na barra | **feito** (`ad20c30`) |
| — | Comentário `ponytail:` desatualizado acima de `keep_cuts_no_worse` | **feito** (`7de9719`) |

### Detalhes do que foi feito

**Ponto 1.** O filtro "nunca passar sobre o que já foi costurado" ([design.rs](src/design.rs), perto de `said_by_hand`) agora vale só para ligações automáticas; o que a letra diz à mão é mantido, como no main.
- Teste novo: `a_link_set_by_hand_on_a_letter_is_kept_not_cut`.
- Testes do PR ajustados:
  - `a_letters_link_never_runs_over_the_stitches_already_sewn`: o ramo manual não afirma mais nada;
  - o gêmeo de ponto corrido passou para link automático;
  - o helper `missed_links` agora aceita como recusa legítima uma ligação manual que passaria sobre pontos. **Revisar este.**
- Só foi confirmado com Oswald "Hello". Inter, Arial e "CAMP" não foram testados um a um.

**Ponto 5.**
- `text_fields` (src/studio/lettering.rs) ganhou o parâmetro `link`; a linha fica depois de Tracking.
- Saiu do painel Stitch (dock.rs) e saiu o `letter_links_button` (chrome.rs).
- Os testes foram renomeados para "text panel"; o teste do botão foi apagado.
- A linha "New Links" do painel Document continua.

**Ponto 3.** Chave por letra (`LetterKey` / `letter_keys` / `decide_ways` em design.rs). Cada letra é identificada pelos glifos g-1, g e g+1 relativos a ela, pelos marks, pelos parâmetros do texto e pelas opções. A decisão guardada serve de semente e é conferida contra o plano com cut exits Off. A busca completa só roda na primeira decisão ou quando uma letra alterada piora.
- Bench: `bench_linked_text_edits` (ignorado, em lettering.rs).
- Testes novos: digitar e apagar, mover e voltar.
- Tempos (texto de 4 linhas, 15 mm, link 3 mm Jump, em ms):

  | Edição | Oswald antes → agora | Georgia antes → agora |
  |---|---|---|
  | digitar uma letra | 1.000 → ~500 | 2.300 → ~1.200 |
  | mover o texto | 930 → ~450 | 2.150 → ~1.100 |
  | editar o vizinho | 783 → ~240 | 1.525 → ~450 |
  | primeiro plano | sem mudança | sem mudança |

- **Atenção:** o resultado pode depender do histórico de edições. No teste, o plano editado deu 14 trims e o plano do zero, 16. Nunca fica pior que o plano com cut exits Off, mas nem sempre é igual ao plano do zero. O Simpsoka pode questionar.
- Editar o objeto vizinho ainda custa 4x a 5x no Oswald.

Testes depois dos pontos 1, 3 e 5: `--lib` 635 passaram; `--features gui --bin zigzag-studio link`, 25 passaram.

### Ponto 2: feito em 2026-12-05

**Reprodução** em `tests/zz_join_repro.rs` (temporário, não vai para o PR): 14 designs pequenos com `join`, início ou fim, comparados entre o upstream/main e este branch.
- Só um piorava: `run_islands`, um fill em duas partes com `join=run` e outro fill a 5 mm. Eram 1 corte no main e 2 aqui. É o caso do Simpsoka.
- Início e fim manuais sem `join` mudam pontos, mas não o número de cortes.

**Correção** (`plan_hidden` em design.rs): quando algum `join` foi ligado pelos pontos mais próximos, o plano é feito de novo sem eles (`plan_shown(.., nearest: false)`, que é o caminho do main). A versão nova só fica com cortes ≤ aos dessa outra. `cut_exits`, `refused_links` e `entry_cut` do cache voltam para os da versão escolhida.
- Teste: `a_join_from_a_fill_of_two_parts_costs_no_more_cuts_than_before_nearest_points` (document/mod.rs). Falha sem a correção (2, 2) e passa com ela (1, 2).
- `run_islands` agora sai idêntico ao main: mesmos pontos e mesmo corte de 6,6 mm.
- `--lib`: 636 passaram (com `ZIGZAG_FONT_DIR`; sem ele, uns 20 testes de letras falham). `--bin zigzag-studio link`: 22 passaram e 3 de `link::tests` falharam (download de link, exige https no profile trial, arquivo fora do PR).
- **Custo:** um design com `join` ligado pelos pontos mais próximos é planejado duas vezes. Não foi medido.
- **Não confirmado:** os 27 designs do Simpsoka não estão aqui. Vale pedir o arquivo reduzido que ele ofereceu, ou que ele rode a conversão de novo.

**Decisão: "nunca pior que o main".** O `join` e o início/fim continuam usando os pontos mais próximos. Planeja-se dos dois jeitos e a versão nova só fica quando tem a mesma quantidade de trims ou menos que o caminho do main.

Pistas da leitura do código, de antes da correção:
- O bloco `link_start` / `link_end` ([design.rs](src/design.rs), por volta da linha 5171 antes das mudanças) define saída e entrada para **todo** `join` entre objetos, mesmo sem texto ligado.
- Esses valores alimentam `start_at` / `end_at` (`.or(link_start[k])`). Com isso o objeto entra nos caminhos de "início/fim manual":
  - `by_nearest` é pulado;
  - `ender` fixa a última peça;
  - `split_for_end` divide o preenchimento para terminar a 1,5 mm da saída. É o provável corte de 6,5 mm dentro do fill.
- Não foi achado por que o próprio join é cortado (5,4 mm). Para descobrir, rode com `ZIGZAG_TRIMS=1`; o Simpsoka ofereceu um arquivo reduzido.
- O texto de ajuda do join em dock.rs e a descrição em tools.rs mudaram para "from the nearest points".

### Revisão do PR #71 inteiro (2026-12-05)

Três revisores leram o PR por partes, (b), (c) e o resto, sem rodar nada. Os achados graves foram conferidos no código. Corrigidos neste branch:

| # | Achado | Correção | Teste |
|---|---|---|---|
| 1 | Editar um texto ligado podia sair pior que cut exits Off: a referência `off` de `decide_ways` herdava os `cut_links` adivinhados pela posição no `cache.last` | `off` montado só de `opt` | `zz_hunt_edits`: 10 → 3 edições piores que Off (ver "Falta") |
| 2 | Join com rota desenhada (`via`) ia para os pontos mais próximos | `b.params.via` entra na lista de casos pulados | `a_run_to_an_object_with_a_way_drawn_to_it_...` |
| 3 | Join de/para texto ligado medido no texto inteiro | medido na última letra (texto antes) ou na primeira (texto depois); `letters_link` reaproveitado em 3 lugares | `a_linked_text_joined_to_the_next_object_leaves_from_its_last_letter` (falha sem a correção) |
| 4 | `plan_hidden` comparava só cortes | compara (cortes, cortes+saltos) | — |
| 5 | Vizinhas de um corte por índice ±1 (um espaço quebrava) | `cut_exits` guarda a letra de entrada; `letter_keys` usa as letras com partes antes e depois e devolve esses intervalos | — (não reproduzido) |
| 6 | O agente podia marcar `letter` fora do texto | `check_letters` em add_text/edit_text, num rascunho do documento, **antes** de mudar algo (erro de ferramenta não desfaz nada; só pânico desfaz) | em `add_text_leaves_letters_unlinked_...` |
| 7 | `st=1` (0,9999 gravado com 3 casas) caía no anel 0 | fração ≤ 0,999 (fora do principal ≥ 0,001); exatamente 1 lido como 0 | `a_start_or_end_on_the_main_outline_just_short_of_its_end_...` |
| 8 | Dica de New Links citava o painel Stitch | "Text panel" (a string muda nos po) | — |
| 9 | Comentário `ponytail:` acima de `keep_cuts_no_worse` desatualizado | reescrito como `shortcut:` | — |
| 10 | Testes de edição só digitavam no fim | digitar na frente e apagar no meio; todos comparam com cut exits Off | 2 testes novos |

Resultados: `--lib` 641 passaram. Studio: 806 passaram e 25 falharam, todos do tipo conhecido (agente/IA, review, language/po, `link::tests`). Nenhum é de letras ou joins.

**Depois da revisão (2026-12-05): dois agentes, trazidos por cherry-pick (`237401a`..`90e371b`, só locais, não enviados):**
- **Plano do zero pior que Off** (`90e371b`): `plan_cached_ways` também aceita as versões `any_column` / `entry_free` com menos cortes quando não são piores que `plain`; `decide_ways` confere `off_tries` com `plan_cached_ways(off)`.
  - `zz_hunt_edits`: edições piores que Off 3 → 0; plano do zero pior que Off 4 → 0; editado pior que o do zero: 0.
  - Teste: `a_linked_text_has_no_more_cuts_than_with_cut_exits_off`.
  - Uma edição piorou mas fica abaixo do Off: Fredoka "Many happy returns", edição 3, 13 → 14 (Off 15, do zero 14).
- **Itens "bom ter"** (`237401a`, `a3da264`, `6cbfb55`, `95d65c3`): `plan_hidden` sai cedo sem cortes nem saltos; `plan_decided` pula texto que `plan_shown` não liga; menu de link compartilhado, constantes da tesoura, `Join::code`, `CutExits::below`; `{:.3}` em `write_move`; as marcas por letra acompanham a edição (`set_lettering_placed`, teste `what_is_said_after_a_letter_stays_with_it_when_the_text_changes`).
- Verificação do branch juntado: `--lib` 644 passaram; studio 806 passaram e 25 falharam, as mesmas 25 de antes.
- **Custo: editar texto ligado ficou mais lento.** Bench `bench_linked_text_edits`, ms, `7882a3b` → `90e371b` (trims iguais; texto sem ligação e primeiro plano sem mudança):

  | Edição (ligado) | Oswald | Georgia |
  |---|---|---|
  | digitar uma letra | ~590 → ~840 | ~1.390 → ~2.140 |
  | mover o texto | 641 → 808 | ~1.310 → ~1.920 |
  | editar o vizinho | 333 → 586 | 538 → 1.203 |

  **Tentado e desfeito (2026-12-05): conferir contra Off só quando a edição piora.** Duas medidas de "piorou" foram testadas: mais cortes que o plano anterior do texto, e mais cortes acima do plano Off simples que antes. As duas passam no `--lib` e no `zz_hunt_edits` sem mudança, mas no bench o Oswald, depois do segundo "mover o texto" (32 cortes), fica em 32 ao digitar, contra 29 com a conferência sempre feita. O Georgia quase não ganhou tempo (digitar ainda ~2,7 s), porque digitar costuma acrescentar um corte. Comparar com o próprio histórico não vê esse desvio. Ficou a conferência sempre feita.
- **Resultado varia entre execuções:** em `decide_ways`, `decided` vem de `cache.ways.values()` (`HashMap`, ordem aleatória por processo) e a semente é o primeiro `same` que bater. Duas execuções iguais deram 29 e 32 no mesmo passo. **Corrigido:** as decisões são lidas em ordem de chave; teste `the_same_edits_of_a_linked_text_plan_the_same_every_time` (falhava em 5 de 7 execuções, ~22 s). Bench duas vezes com cortes idênticos (Oswald digitando: 29); `zz_hunt_edits` sem mudança; `--lib` 645.
- **Não resolvido:** quando todas as letras do texto editado já foram decididas antes (caminho `missing.is_empty()`), `decide_ways` reaproveita as ways sem conferir contra Off.

### Ponto 4: mapa da divisão

- **(a) Marcas, sai limpo (não toca design.rs):**
  - canvas.rs (`run_move`), gpu.rs, formats/preview.rs (`write_move`);
  - icons.rs (`scissors`);
  - dock.rs (`paint_mark`);
  - descrição de `render_preview` em tools.rs;
  - a entrada no CHANGELOG e as strings po correspondentes.
- **(b) Saídas e joins pelo ponto mais próximo:**
  - em design.rs: `Exit`, `LINK_TOLERANCE`, `split_to_end`, `bridge_cuts`, `way_under_rest`, `closest_points`, `nearest_on` e o bloco `link_start`/`link_end`;
  - `ender` e `split_for_end`;
  - plan_keep.rs;
  - `links_and_exits_json` em tools.rs.
- **(c) Letras ligadas, por cima de (b):**
  - em design.rs: `CutExits`, `plan_decided`, `keep_cuts_no_worse`, `TextWays` e o que for de letter links em `plan_shown`;
  - measure.rs, `params.link`, `text_link` em document/mod.rs, lettering.rs;
  - machines.rs (New Links);
  - em tools.rs: `link`, `letters` e `text_link`.
- O difícil é `plan_shown`, com uns 57 trechos entrelaçados de (b) e (c). Isso pede um branch novo a partir do upstream/main, com squash, como foi feito com o #65.

### Arquivos po (no fim, antes de abrir os PRs)

Não foram regenerados. Saem três strings do botão: "Letter Links" e as duas dicas. A dica de New Links mudou ("Stitch panel" → "Text panel").

O procedimento no Windows:
1. Regenerar para o upstream e para o branch, cada um num worktree LF (`core.autocrlf=false`).
2. Fazer o diff dos dois resultados.
3. Aplicar com `patch -p1` sobre os po do upstream (que vêm em ordem de mac).

O teste `new_interface_text_is_translatable` falhou depois do ponto 5. Confirmar se é baseline.

## Ordem sugerida a partir daqui

1. ~~PR #71, ponto 2~~ (feito em 2026-12-05).
2. ~~Revisão do PR #71 inteiro~~ (feita e corrigida em 2026-12-05; ver "Falta" acima).
3. ~~Investigar por que o plano do zero de um texto ligado passa do cut exits Off~~ (feito; falta decidir o custo de tempo, ver acima).
4. Dividir o #71 em (a), (b) e (c).
5. Atualizar os po.
6. PR #70: reduzir o resto do tempo e reescrever o texto do PR.
7. Responder aos comentários do Simpsoka nos dois PRs.

## Cuidados com a máquina (valem em qualquer uma)

- **Um diretório de build (`CARGO_TARGET_DIR`) por worktree.** Com o mesmo diretório, o cargo considera "fresco" o binário do outro worktree e roda o código errado sem avisar. Foi isso que invalidou a primeira medição.
- Builds `--profile trial` precisam de `ZIGZAG_FONT_DIR=<repo>/fonts`; sem isso, Oswald, Fredoka e as outras caem em outra fonte sem avisar.
- O studio tem uma memória (memo) dentro do processo: só a primeira execução de cada fonte mede o "primeiro plano" de verdade.
- No PC de 15 GB, um cargo por vez, com `-j 4` e `--test-threads 4`.
- No Windows, cerca de 23 testes do studio falham mesmo no upstream limpo (painéis de agente/IA e testes de po/glossário por causa de CRLF). Compare nomes contra um baseline em vez de contar falhas.
- Os arquivos estão em CRLF neste checkout. `sed -i` tira os `\r`.
- Commits são feitos como `git -c user.name=artapo -c user.email=211977470+artapo@users.noreply.github.com commit ...`.
- Fica de fora de tudo que vai para o upstream: `docs/superpowers/`, os testes `tests/zz_*` e nomes pessoais em CHANGELOG e mensagens de commit.
