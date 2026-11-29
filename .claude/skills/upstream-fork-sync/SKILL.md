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
4) verifica con cargo fmt (mai --all), cargo check -p app, cargo test -p app, cargo test -p calling --lib, cargo test -p app-base ui_locale e layout_guard;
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

PR e issues con token già configurato in git (non stampare il token):

```bash
TOKEN=$(printf 'protocol=https\nhost=github.com\n\n' | git credential fill | sed -n 's/^password=//p')
curl -sS -H "Authorization: token $TOKEN" \
  'https://api.github.com/repos/danieldaeschle/rusty-teams/pulls?state=open&per_page=60' \
  | jq -r '.[] | [.number,.draft,.title,.mergeable_state] | @tsv'
curl -sS -H "Authorization: token $TOKEN" \
  'https://api.github.com/repos/danieldaeschle/rusty-teams/issues?state=open&per_page=60' \
  | jq -r '.[] | select(.pull_request|not) | [.number,.title] | @tsv'
```

### 3. Merge dei commit generali

```bash
git merge --no-ff upstream/main -m "merge: integrate upstream main"
```

Regole di risoluzione conflitti:

- **Prendi upstream** per security, parser URL, API e fix generali.
- **Preserva il fork** per: catalogo italiano (`en/de/it` per ogni chiave), PR gate con soglia 400 righe, update manuali su Windows,名字/ADR rinumerati, feature già presenti solo nel fork.
- Se una PR upstream risolve lo stesso problema di un patch fork, preferisci upstream e rimuovi il patch duplicato.
- Dopo ogni risoluzione: `git add -A`, `cargo check -p app`, poi `git commit --no-edit`.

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
cargo check -p app
cargo test -p app
cargo test -p calling --lib
cargo test -p app-base ui_locale
cargo test -p app layout_guard
```

`cargo fmt --all` è vietato: riscrive `vendor/`.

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
