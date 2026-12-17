# Cartoon animation validation

The installed library contains 337 clips: 77 built-in, 120 UAL1, 134 UAL2,
and six Meshy clips. The cartoon bodies currently use the shared hm08 topology
with male/female cartoon offsets. This audit exercises that runtime path.

## Coverage

`tests/animation_libraries.rs` evaluates every installed clip at 17 evenly spaced
times, including both endpoints, for male and female cartoon bodies, streetwear
(tee, jeans, shoes), and suits (pantsuit / suit and tie, shoes). That is 34,374
posed character samples. It checks finite transforms, finite vertices,
root-relative bounds, and stretching of surface edges at least 10 mm long.
The stock construction matrix covers 53 selectable garments for each sex
(106 builds). The detailed animation diagnostic is written to `/tmp/cartoon-animation-audit/sweep.json`.

The broad stretch ceilings catch catastrophic regressions; they are **not a
visual-quality acceptance test**. Sparse temporal sampling cannot prove absence
of clipping between samples. Stock garment construction and rest/walk contact
regressions are covered separately in `tests/cartoon_stock_wardrobe.rs`.
A focused foot-boundary test also skins 17 crawl phases for both sexes with
game/full skeletons and A/T rest poses (eight cases), requires a nonempty
foot/toe boundary, and bounds its stretch.

## Corrections

- Cartoon toe pivots are fitted to the foot/toe skin-weight boundary before
  computing bind matrices. The correction blends with cartoon strength. In the
  17-phase Crawl_Enter sweep, the foot/toe boundary peaked at 2.12× edge stretch
  for the female body and 2.01× for the male body.
- Adaptive cartoon stock garments receive a bounded body-clearance pass against
  the complete body, including anatomy hidden by wardrobe masks (3 mm clearance,
  maximum 40 mm correction).
- Cartoon suit-jacket and baggy-jeans skin weights receive one mesh-adjacency
  smoothing pass to reduce abrupt weight changes at seams.
- Automated GUI captures continue rendering without focus and fail after a
  timeout instead of waiting indefinitely.

## Known remaining limitations

Clipping and excessive deformation are reduced, not eliminated. Deep bends,
swimming, kneeling, and some suit panels still need garment-specific corrections.
The automated contact counter also includes intentional hand/body contact with
clothing; a nonzero count is not equivalent to that many visible holes. Successful
construction or finite skinning does not certify that a wardrobe fits well.

Final focused contact checks (one sampled walk pose):

| Wardrobe | Female rest / walk | Male rest / walk |
| --- | ---: | ---: |
| Suit | 5 / 70 | 4 / 103 |
| Streetwear | 76 / 89 | 66 / 127 |

During the clearance experiment, the three-sample all-clip contact totals fell
by approximately 52–57% for suits and 22–29% for streetwear. Those measurements
preceded the final toe correction and are comparative diagnostics, not final
quality guarantees. An experimental garment-displacement smoothing pass was
discarded because it introduced additional suit-panel gaps.

## Reproduce

```sh
cargo test --test animation_libraries -- --nocapture
cargo test --test cartoon_stock_wardrobe -- --nocapture
cargo test --test cartoon_regressions
cargo check --no-default-features
```

For specific wardrobe and animation combinations:

```sh
cargo run --bin human-cli -- wardrobe test outfit.wardrobe.json \
  --input character.json --clip idle,walk --samples 5 --report fit-report.json
```

Set `cartoon.enabled` and the desired gender/morphology in `character.json`.
Inspect the report's contact counts and warnings as well as its success flag.
