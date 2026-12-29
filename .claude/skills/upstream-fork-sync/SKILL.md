---
name: upstream-fork-sync
description: Sincronizza il fork Rusty Teams con upstream, valuta le PR aperte, integra solo quelle sicure, risolve i conflitti preservando le scelte del fork, verifica e prepara il rilascio.
---

# Upstream fork sync

## Prompt pronto

Copia e incolla questo prompt in una nuova sessione agente:

```text
Aggiorna il mio fork di rusty-teams da upstream. Leggi AGENTS.md, GUARDRAILS.md e CONTRIBUTING.md, poi:
1) fetch di upstream, elenca i commit nuovi e le PR/issues aperte;
2) merge di upstream/main nel fork, risolvendo i conflitti: security e fix generali da upstream, localizzazione italiana, PR gate, update manuali e scelte fork preservate;
3) integra solo le PR upstream pronte e mergeable: salta draft, needs info e changes requested; per ogni PR integrata fai review del diff e risolvi i conflitti mantenendo le scelte del fork;
4) verifica con cargo fmt (mai --all) e i test del workspace, mai con -p;
5) se la versione cambia, prepara changelog, build release Windows, tag e release GitHub;
6) dimmi cosa hai integrato, cosa hai scartato e perché, con i comandi eseguiti.
Non aprire PR upstream e non usare dati di account reali.
```

## Workflow

### 1. Precondizioni

- Worktree pulito: `git status --short`.
- Leggi sempre `AGENTS.md`, `GUARDRAILS.md`, `CONTRIBUTING.md`; in caso di dubbio prevalgono loro.
- Nessun dato reale di Teams in codice, log o screenshot: solo `--demo`.

### 2. Inventario

```bash
git fetch upstream origin --prune
git log --oneline main..upstream/main
git rev-list --left-right --count main...upstream/main
```

PR e issues con `gh` (`gh pr list -R danieldaeschle/rusty-teams`, solo lettura).

### 3. Merge dei commit generali

```bash
git merge --no-ff upstream/main -m "merge: integrate upstream main"
```

Regole di risoluzione conflitti:

- **Prendi upstream** per security, parser URL, API e fix generali. Se upstream fa la stessa cosa di un patch del fork, togli il patch (decisione 0010 in `rusty-teams-docs`).
- **Preserva il fork** per: modalità di aggiornamento (solo una copia Linux installata si sostituisce da sola), `repository.rs` che nomina il fork, Agents/MCP spento, trascrizione su richiesta, accento e font per account, testi italiani (vale il testo del fork solo per le chiavi che il fork ha cambiato), hardening.
- Ogni lingua completa (vedi il test in `ui_locale.rs`) deve avere le chiavi del fork.
- Dopo la risoluzione: `cargo check --workspace --lib --bins --tests --keep-going`, poi `git add -A` e commit.
- Upstream si muove in fretta: fissa il commit da integrare prima di iniziare.

### 4. PR aperte

Integra solo se:

- non è draft;
- `mergeable_state` è `clean` (o conflitti piccoli e comprensibili);
- non ha `status: needs info` o `changes requested`;
- non sovrappone due strategie diverse per lo stesso bug.

Per ogni PR:

```bash
git fetch upstream "refs/pull/<N>/head:refs/remotes/upstream/pr-<N>"
git merge --no-ff upstream/pr-<N> -m "merge: PR #<N> - <titolo>"
git diff origin/main...HEAD   # review del cambiamento
```

Dopo il merge: review indipendente del diff, test mirati, commit.

Scarta e motiva: draft, needs info, changes requested, PR che richiedono test live non disponibili o che duplicano fix già nel fork.

### 5. Verifica

```bash
cargo fmt
CARGO_BUILD_JOBS=4 cargo test --workspace --no-run
cargo test --workspace --no-fail-fast
cargo test --workspace --doc
```

- `cargo fmt --all` è vietato: riscrive `vendor/`. Mai `cargo test -p <crate>` (vedi `AGENTS.md`).
- Con troppi job la memoria finisce in fase di link.
- I test a tempo di `calling` possono fallire sotto carico: rieseguili da soli prima di considerarli regressioni.

### 6. Changelog e release

Se la versione workspace cambia:

1. Aggiorna `Cargo.toml` e `CHANGELOG.md` con la data corrente.
2. `cargo build -p app --release`.
3. Commit `chore(release): 0.7.0-rc.N`.
4. `git push origin main`, tag `v0.7.0-rc.N`, push tag.
5. Pubblica la release GitHub con l'asset `rusty-teams-<versione>-windows-amd64.exe` e riporta SHA-256.

### 7. Report finale

Nel rispondi sempre:

- commit merge e PR integrate;
- PR/issues scartati e motivo;
- test eseguiti ed esito;
- release e link asset, se generata;
- cosa non è stato verificato (account reale, Mac/Linux live).
