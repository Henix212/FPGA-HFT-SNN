# Capture live Binance — Order Book L2 + Trades (session jointe)

**Statut :** prérequis bloquant avant LOB replay / SNN / FPGA  
**Instrument V1 :** `BTCUSDT` (spot)  
**Objectif :** une seule timeline où depth et trades sont enregistrés **ensemble**, rejouable hors-ligne.

> Binance Vision (`data.binance.vision`) fournit `aggTrades` / `trades` / `klines` **uniquement**.  
> **Aucun archive historique d’order book.** Le L2 se capture en live.

Les fichiers Vision déjà téléchargés dans `data/raw/binance/btcusdt/` sont optionnels (tests parser). Ils **ne** se calent **pas** sur un book live.

---

## 1. Principe (non négociable)

```
┌─────────────────────┐
│  WS depth@100ms     │──┐
└─────────────────────┘  │
                         ├──► RECORDER ──► session_YYYYMMDD_HHMMSS/
┌─────────────────────┐  │                    ├── meta.json
│  WS aggTrade        │──┘                    ├── snapshot_*.json
└─────────────────────┘                       ├── events.jsonl (ou .bin)
┌─────────────────────┐                       └── checksums (optionnel)
│  REST /api/v3/depth │──► snapshot initial + resync
└─────────────────────┘
```

- **Un process, une session, un dossier.**
- Pas de merge a posteriori entre un CSV Vision d’un jour J et un book du jour K.
- Au replay : on lit `events` dans l’ordre → book et trades restent cohérents.

---

## 2. Endpoints (market-data only, sans API key)

| Rôle | URL |
|---|---|
| REST snapshot | `https://data-api.binance.vision/api/v3/depth?symbol=BTCUSDT&limit=1000` |
| WS combiné | `wss://data-stream.binance.vision:443/stream?streams=btcusdt@depth@100ms/btcusdt@aggTrade` |
| Time (debug) | `https://data-api.binance.vision/api/v3/time` |

Alternatives WS (même machine) :
- Depth seul : `wss://data-stream.binance.vision:443/ws/btcusdt@depth@100ms`
- Trades : `wss://data-stream.binance.vision:443/ws/btcusdt@aggTrade`

Préférer le **stream combiné** pour un seul socket et un ordre de réception plus simple.

Doc officielle à suivre pour le book local :  
[How to manage a local order book correctly](https://developers.binance.com/docs/binance-spot-api-docs/web-socket-streams#how-to-manage-a-local-order-book-correctly)

---

## 3. Séquence de démarrage (ordre exact)

1. Créer le dossier session :  
   `data/raw/binance/btcusdt/sessions/session_YYYYMMDD_HHMMSS/`
2. Écrire `meta.json` (symbole, start_utc, host, git commit, versions).
3. Ouvrir le WebSocket combiné ; **bufferiser** les messages `depthUpdate` reçus (ne pas les appliquer encore).
4. Appeler REST `GET /api/v3/depth?symbol=BTCUSDT&limit=1000`.
5. Sauver la réponse brute → `snapshot_0001.json` (inclut `lastUpdateId`).
6. Initialiser le book local avec ce snapshot.
7. Dans le buffer WS, **dropper** les events avec `u < lastUpdateId`.
8. Prendre le premier event tel que `U <= lastUpdateId+1` **et** `u >= lastUpdateId+1` ; appliquer celui-ci puis tous les suivants.
9. À partir de là, chaque message WS (depth **et** aggTrade) est :
   - appliqué en mémoire (depth → book ; trade → compteurs optionnels)
   - **append** dans `events.jsonl` avec horodatage
10. Heartbeat / flush disque périodique (ex. toutes les 1–5 s).
11. À l’arrêt (Ctrl+C) : flush final, `meta.json` → `end_utc`, compteurs, `status: clean|aborted`.

### Resync si gap

Si un `depthUpdate` arrive avec `U > local_update_id + 1` (trou) :

1. Logger `GAP` dans les events / un `gaps.log`.
2. Reprendre depuis l’étape 3 (nouveau snapshot + re-buffer).
3. Marquer la session : `resync_count += 1` (utilisable au replay pour segmenter).

Sans resync correct, le book diverge silencieusement → features SNN pourries.

---

## 4. Contenu des fichiers de session

### `meta.json` (exemple de champs)

```json
{
  "exchange": "binance_spot",
  "symbol": "BTCUSDT",
  "streams": ["btcusdt@depth@100ms", "btcusdt@aggTrade"],
  "rest_snapshot": "https://data-api.binance.vision/api/v3/depth?symbol=BTCUSDT&limit=1000",
  "started_at_utc": "...",
  "ended_at_utc": "...",
  "status": "clean",
  "resync_count": 0,
  "event_count": 0,
  "depth_count": 0,
  "trade_count": 0,
  "notes": ""
}
```

### `snapshot_NNNN.json`

Réponse REST brute (`lastUpdateId`, `bids[]`, `asks[]`).

### `events.jsonl` (une ligne JSON = un event)

Champs communs recommandés :

| Champ | Description |
|---|---|
| `seq` | Compteur monotone local (0, 1, 2, …) |
| `recv_ts_ns` | Horloge locale à la réception (monotonic ou UTC ns) |
| `exch_ts_ms` | Timestamp exchange si présent (`E` / `T`) |
| `type` | `SNAPSHOT` \| `DEPTH` \| `TRADE` \| `GAP` \| `RESYNC` |
| `payload` | Message Binance brut (ou champs normalisés) |

Exemples de lignes (schéma indicatif) :

```json
{"seq":0,"recv_ts_ns":...,"type":"SNAPSHOT","payload":{"lastUpdateId":123,"bids":[...],"asks":[...]}}
{"seq":1,"recv_ts_ns":...,"exch_ts_ms":...,"type":"DEPTH","payload":{"U":...,"u":...,"b":[...],"a":[...]}}
{"seq":2,"recv_ts_ns":...,"exch_ts_ms":...,"type":"TRADE","payload":{"a":...,"p":"...","q":"...","m":true,"T":...}}
```

**Règle :** conserver assez de brut pour rejouer sans ambiguïté. La normalisation vers le protocole FPGA 24 B vient **après**, dans un second outil.

---

## 5. Checklist machine avant de lancer

- [ ] Réseau stable (Ethernet préférable au Wi‑Fi pour une longue capture)
- [ ] Disque : prévoir large (ordre de grandeur : **plusieurs Go / jour** selon verbose JSON)
- [ ] NTP / horloge système à peu près correcte
- [ ] Pas de sleep machine / VPN qui coupe le WS
- [ ] Process capable de tenir des heures (tmux / `nohup` / service)
- [ ] Dossier sous `data/raw/...` (déjà gitignoré pour les payloads)
- [ ] Test court **5 minutes** d’abord, validation replay, puis run long

### Durées recommandées

| Phase | Durée | But |
|---|---|---|
| Smoke | 5–15 min | Vérifier sync book + écriture |
| Dev | 1–2 h | Features + premier training |
| Dataset | une nuit / week-end | Volume pour SNN |

---

## 6. Validation après capture (obligatoire)

Avant de considérer la session utilisable :

1. `meta.status == clean` (ou documenter pourquoi `aborted`).
2. `depth_count > 0` et `trade_count > 0`.
3. Rejouer les events dans un **book local soft** :
   - pas de crash sur qty=0 (niveau supprimé)
   - spread ≥ 0 la plupart du temps (crossed book = bug sync)
   - après chaque resync, TOB cohérent
4. Spot-check : autour d’un gros trade, le book a bougé côté ask/bid aggressé.
5. Compter les `GAP` / `RESYNC` : trop fréquents ⇒ réseau ou bug logique.

Tant que cette validation n’est pas verte : **ne pas** entraîner le SNN ni brancher le FPGA dessus.

---

## 7. Utilisation en aval (une fois la session OK)

```
session/events.jsonl
        │
        ▼
 soft LOB reconstruit (Rust/Python)
        │
        ├─► features OBI / OFI / spread / Δmid
        ├─► spike encoding (aligné FPGA) — `docs/SNN_SPIKE_ENCODING.md`
        └─► normalisation → paquets 24 B (plan.md §5.8)
                │
                ▼
         exchange_simulator / UART → Basys3
```

Les CSV Vision historiques restent hors de ce flux, sauf tests unitaires du décodeur TRADE.

---

## 8. Implémentation

```
software/
  Cargo.toml
  crates/lob/
  data/binance_capture/     # recorder WS + snapshot REST
  data/binance_validate/    # replay soft book + checks §6
```

```bash
cd software && cargo build --release -p binance_capture -p binance_validate
# depuis la racine du repo :
./software/target/release/binance_capture --root . --duration-secs 900   # smoke 15 min
./software/target/release/binance_validate data/raw/binance/btcusdt/sessions/session_YYYYMMDD_HHMMSS
```

Ne commence le LOB replay FPGA / SNN qu’avec au moins **une session smoke validée** (§5–§6).

---

## 9. Erreurs fréquentes

| Erreur | Effet |
|---|---|
| Appliquer le WS avant le snapshot | Book faux dès la 1ʳᵉ seconde |
| Ignorer un gap `U` | Divergence silencieuse |
| Capturer depth un jour, trades Vision un autre | Aucune cohérence microstructure |
| JSONL sans flush | Perte de fin de session au kill |
| Uniquement `@trade` sans depth | Pas d’OBI/OFI/spread hardware-grade |

---

## 10. Décision go / no-go

| Condition | Action |
|---|---|
| Pas encore de recorder session jointe | **Stop** — implémenter ça d’abord |
| Smoke 15 min validé | OK pour développer replay soft |
| Session ≥ 1–2 h clean | OK pour features + proto SNN |
| Vision CSV seuls | **No-go** pour order book / alpha L2 |

**Go projet LOB+SNN = au moins une capture `depth + aggTrade` validée sur disque.**
