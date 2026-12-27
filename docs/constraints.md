# Constraints

## Geprüft

- **Keine Server-Komponente.** Das Tool läuft vollständig lokal; es gibt kein Backend
  und keinen Dienst, an den Daten gehen. Der einzige Netzwerkverkehr geht an
  Google-APIs und an den lokalen OAuth-Redirect-Listener.
- **Read-only Google-Zugriff.** Die angeforderten Scopes sind
  `analytics.readonly` und `webmasters.readonly`. Schreibende Google-Operationen sind
  damit ausgeschlossen.
- **Kein BigQuery.** Das Produkt setzt ausschließlich auf die GA4 Data API und die
  Search Console API. BigQuery bleibt bewusst außen vor und dürfte später höchstens
  als optionaler Zusatz dazukommen, ohne den Kern-Workflow zu ersetzen.
- **OAuth-Credentials zur Compile-Zeit.** Ohne `GOOGLE_CLIENT_ID` /
  `GOOGLE_CLIENT_SECRET` beim Build enthält das Binary Platzhalter und schlägt beim
  ersten Login mit einer klaren Meldung fehl. Deshalb `make build` / `make release`
  statt `cargo build` direkt.
- **Release-Plattformen.** dist baut macOS arm64, Linux x86_64 und arm64 (musl) sowie
  Windows x64 und arm64 (`dist-workspace.toml`). Intel-macOS wird nicht unterstützt;
  `install.sh` erkennt Darwin/x86_64 und verweist auf den Build aus dem Quellcode, statt den
  Installer ins Leere laufen zu lassen.
- **OAuth-Client im Release-Build.** Die Secrets `GOOGLE_CLIENT_ID` und
  `GOOGLE_CLIENT_SECRET` kommen über `.github/build-setup.yml` (von dist in den Build-Job
  eingefügt) in die Umgebung. Fehlen sie, bricht der Build-Job ab, statt ein Binary ohne
  Login zu veröffentlichen.
- **MSRV 1.88**, in CI gegen einen 1.88-Toolchain geprüft. Den Wert setzt nicht
  dieses Crate, sondern der Abhängigkeitsbaum: `image` und `time` verlangen 1.88,
  `runemark` nur 1.85. Er gilt für das committete `Cargo.lock` — ohne Lockfile wäre
  die Zahl eine Momentaufnahme. Die Edition bleibt 2021.
- **Farbausgabe** folgt `NO_COLOR` und schreibt bei Umleitung reinen Text — durchgesetzt
  durch die eine `Console` in `src/ui/style.rs`.
- **GA4-Datenhorizont.** Aggregierte Standardberichte, kein Rohdatenzugriff: keine
  Event-Sequenz-/Funnel-Analysen, keine exakte Query-zu-Conversion-Attribution, keine
  Joins gegen CRM/CMS.
- **Search-Console-Verzug.** Endgültige Daten erscheinen erst nach zwei bis drei Tagen.
  Alle Search-Console-Fenster enden deshalb `helpers::SC_LAG_DAYS` (3) Tage vor heute
  (`helpers::sc_period` / `sc_prev_period`), GA4-Fenster gestern. Ein Fenster bis gestern
  ließe jeden Trend zu negativ aussehen.
- **Rate Limits.** Google-Aufrufe werden maximal dreimal wiederholt (Backoff,
  `Retry-After`), Timeout 30 Sekunden. Länger laufende Exporte mit hohem `--limit`
  können dadurch scheitern statt beliebig zu warten.

## Annahmen (nicht verifiziert, bei Gelegenheit klären)

- Für die Google-OAuth-Verifizierung braucht die öffentliche Seite eine erreichbare
  Privacy Policy. Die Produktseite auf casoon.de ist abgeschaltet; die Projektseite
  (`https://casoon.github.io/auditmyvisitors/`) ist der zentrale Ort, README und OAuth
  verweisen auf `docs/guides/data-and-privacy/`. Offen: ob Google diese Seite als
  Privacy Policy akzeptiert. (Issue #1)
