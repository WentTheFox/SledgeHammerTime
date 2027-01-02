# Visual parity tests

Runs the Rust app from this checkout next to the last PHP release that served hammertime.cyou, does the same things to both and fails if the
screens differ by a pixel or the databases end up holding different things.

```sh
pnpm exec playwright install chromium   # once
pnpm run test:parity
```

Docker is the only other requirement. Each worker gets its own pair of apps and databases, seeded from `db/fixture.ts` before every test,
so tests are independent and run in parallel.

## Options

| Variable | Default | |
|---|---|---|
| `PARITY_WORKERS` | `2` | Pairs of apps to run at once |
| `PARITY_PHP_TAG` | `4d25562`, the last PHP release | Commit of the published PHP images to compare against |
| `PARITY_RUST_TAG` | unset | Use published Rust images with this tag instead of building the checkout |
| `PARITY_SKIP_BUILD` | unset | Reuse the `parity.local/*:dev` images from an earlier run |
| `PARITY_MODE` | `cross` | `php` or `rust` puts the same app on both sides, to tell flakiness from a real difference |
| `PARITY_KEEP` | unset | Leave the containers running afterwards |

## Writing a test

Specs use the `pair` fixture from `support/pair.ts`: `visit` and `both` act on the two apps, `checkpoint` compares screenshots, `stored`
asserts on both databases. A new route also has to be listed at the bottom of `specs/routes.spec.ts`.

When a difference is real but not going to be fixed right now, describe it in [KNOWN_DIFFERENCES.md](KNOWN_DIFFERENCES.md) and mark the
test with `test.fail(true, 'KNOWN_DIFFERENCES.md: …')`. It keeps running, and Playwright reports it once it starts passing.
