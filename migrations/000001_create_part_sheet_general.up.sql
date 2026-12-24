-- General part sheet: data common to every machine on the line.
-- One row per Save request, i.e. one row per part per operation. History is
-- kept: the sheet is enriched as the part travels, and each version is a row.
CREATE TABLE IF NOT EXISTS part_sheet_general
(
    -- Produced by the gateway, never read from a machine. Stamped when the row
    -- is queued in redb, never at insertion time: a retried insert must be
    -- byte-identical to the first attempt for deduplication to work.
    saved_at   DateTime64(3, 'UTC') CODEC(DoubleDelta, ZSTD(1)),
    machine_id LowCardinality(String),

    -- BrowseName of the mailbox the Save request came from, stored verbatim
    -- (no prefix stripping, no normalisation). A machine may have several
    -- mailboxes (e.g. `…OP30In`, `…OP30OkOut`, `…OP30ScrapOut`), and this tells
    -- which point of the part's path through the machine the row records.
    --
    -- The name is chosen by the machine builder, not by a contract: renaming a
    -- mailbox on the PLC splits the history. Fine for investigating an event,
    -- not something to build business queries on. Deliberately kept out of the
    -- sorting keys for the same reason.
    mailbox    LowCardinality(String),

    -- Part identifier. Kept as a real column rather than MATERIALIZED from
    -- `data.NumeUniq`, for three reasons:
    --   * it is the pivot of the traceability protocol — the gateway generates
    --     it, writes it back to the machine, and uses it as the redb cache and
    --     outbox deduplication key — so it is held in hand before the row is
    --     built and costs nothing to write;
    --   * a MATERIALIZED column is stored, so deriving it would keep the value
    --     twice (once in the JSON subcolumn, once in the column);
    --   * the sorting key would then depend on JSON parsing, and a missing
    --     `NumeUniq` silently yields an empty key.
    part_id    FixedString(23),

    -- General part sheet payload. Path names are OPC-UA BrowseNames, compared
    -- byte-for-byte against the browse result — no case folding, no
    -- normalisation.
    --
    -- `NumeUniq` is SKIPPED: the gateway sends it inside `data` like any other
    -- general part sheet variable, but it is already carried by `part_id`
    -- above. Without the SKIP it would land as a Dynamic path and be stored
    -- twice.
    --
    -- Why a JSON column rather than 17 typed columns: it gives the gateway one
    -- single code path for both part sheets, and it removes the whole "schema
    -- mismatch" failure class — an undeclared variable becomes a new path
    -- instead of a rejected insert, so nothing lands in the dead-letter queue
    -- and no ALTER is needed.
    --
    -- Why declare the types anyway: they show up in `DESCRIBE TABLE`, so this
    -- block is readable documentation; they are stored as real typed
    -- subcolumns rather than Dynamic; and `MATERIALIZED data.X` needs no cast.
    -- Note the enforcement is partial — an unparsable value is rejected, but a
    -- coercible one is silently converted (`42` into a String path becomes
    -- `"42"`). Monitor drift with:
    --
    --     SELECT DISTINCT arrayJoin(JSONDynamicPathsWithTypes(data))
    --     FROM traceability.part_sheet_general
    --     WHERE saved_at > now() - INTERVAL 1 DAY
    --
    -- Two consequences of declaring a path: it is ALWAYS materialised, so an
    -- absent variable is indistinguishable from `false` / `''` / `[]` (the
    -- startup conformance check is what guarantees presence); and adding one
    -- later triggers a MUTATION, unlike a plain `ADD COLUMN`. Schedule it.
    --
    -- `LowCardinality` on the strings only: references, batches, scrap reasons
    -- and operator names have few distinct values per monthly partition. NOT on
    -- `Bool` or `Array(Bool)`, where a dictionary costs more than it saves.
    --
    -- The order below groups fields by meaning for the reader; ClickHouse
    -- re-sorts declared paths alphabetically, as `SHOW CREATE TABLE` shows.
    data JSON(
        RefePiecForg            LowCardinality(String), -- forged part reference
        LotMati                 LowCardinality(String), -- material batch
        RefePiecFini            LowCardinality(String), -- finished part reference
        PiecAnnoChgtRefPiecFini Bool,                   -- announces a finished-ref change
        PiecAnnoChgtLotMati     Bool,                   -- announces a batch change
        SuivTravPiecParPost     Array(Bool),            -- worked, by station
        SuivConfPiecParPost     Array(Bool),            -- conforming, by station
        QuiDeclNonConf          LowCardinality(String), -- non-conforming declaration issuer
        QuiDeclConf             LowCardinality(String), -- conforming declaration issuer
        ProgReceMach            LowCardinality(String), -- machine recipe program full name
        SuivPostAvecPassTrav    Array(Bool),            -- pass-through, by station
        SuivPrelPiecParPost     Array(Bool),            -- sampled, by station
        SuivRejePiecParPost     Array(Bool),            -- rejected, by station
        RefePiecFiniInco        Bool,                   -- inconsistent finished ref
        PiecTravInco            Bool,                   -- inconsistent worked part
        PiecNonConfAmon         Bool,                   -- non-conforming upstream
        LotMatiInco             Bool,                   -- inconsistent material batch
        PiecRebu                Bool,                   -- scrapped
        DeclRebuMoti            LowCardinality(String), -- scrap reason
        DeclRebuQui             LowCardinality(String), -- scrap declared by
        SKIP NumeUniq                                   -- carried by `part_id`
    ),

    -- Decomposition of `part_id`, as built by `create_part_identifier`:
    --   1- 9  normalised part reference, 9 digits
    --  10-11  raw material batch, 2 ASCII characters
    --  12-13  production line identifier, 2 digits
    --  14-15  year, 2 digits
    --  16-18  day of year, 3 digits
    --  19-23  per-day serial number, 5 digits
    --
    -- `part_ref` is the canonical grouping key: it is distinct from
    -- `data.RefePiecForg` / `data.RefePiecFini`, which are the raw references.
    --
    -- The conversions are STRICT on purpose — no `…OrZero`. A malformed part_id
    -- is an anomaly, not data to salvage, and must not be quietly turned into a
    -- sentinel date. Be aware of what strictness costs: `toUInt8` throws on a
    -- short or non-numeric value, and a throwing MATERIALIZED expression fails
    -- the insert of the WHOLE batch (verified on 26.8: `Code: 32` on a short
    -- id, `Code: 6` on a non-numeric one).
    --
    -- Two obligations follow:
    --   * the gateway MUST validate the part_id format before queueing, so the
    --     machine gets an error response code, holds the part and retries —
    --     nothing malformed ever reaches redb, and this check never fires;
    --   * the drain MUST bisect a batch on a 4xx to isolate the offending row,
    --     instead of dead-lettering thirty sound rows with it.
    part_ref    FixedString(9) MATERIALIZED substring(part_id, 1, 9),
    line_id     FixedString(2) MATERIALIZED substring(part_id, 12, 2),
    produced_on Date           MATERIALIZED makeDate(2000 + toUInt8(substring(part_id, 14, 2)),
                                                     toUInt16(substring(part_id, 16, 3))),  -- editorconfig-checker-disable-line

    -- No index on `part_id`: it is already in the sorting key.
    -- `data.LotMati` is indexable directly, so no promoted column is needed —
    -- and it should be effective because the sorting key starts with the part
    -- reference, whose batch characters sit at positions 10-11 of `part_id`,
    -- making the batch strongly correlated with the physical order.
    INDEX idx_ref   part_ref     TYPE bloom_filter(0.01) GRANULARITY 4,
    INDEX idx_batch data.LotMati TYPE bloom_filter(0.01) GRANULARITY 4
)
ENGINE = MergeTree
PARTITION BY toISOYear(saved_at)
-- Part-centric ordering: the critical query is "everything about this part"
-- (customer claim, recall, expertise), so `part_id` leads despite being high
-- cardinality — a point lookup on a non-leading key would scan. `line_id` is a
-- cheap low-cardinality discriminator ahead of it, useful only if several lines
-- ever write to this table; with a single line it is constant and free.
--
-- No TTL, deliberately: a TTL would silently delete regulatory records. At the
-- estimated rate retention is a storage question, not a performance one — revisit
-- if that changes.
ORDER BY (line_id, part_id, saved_at)
COMMENT 'General part sheet — one row per Save request, full history kept';
