-- Operation part sheet: data specific to each operation on the line.
CREATE TABLE IF NOT EXISTS part_sheet_operation
(
    -- Same gateway-owned columns as above, same rationale.
    saved_at   DateTime64(3, 'UTC') CODEC(DoubleDelta, ZSTD(1)),
    machine_id LowCardinality(String),
    mailbox    LowCardinality(String),
    part_id    FixedString(23),

    -- Bare `JSON`, with no declared paths: unlike the general sheet, this
    -- payload is heterogeneous BY DESIGN — each machine exposes its own
    -- variables — so there is no contract to declare or to check. Declaring
    -- types here would mean either one table per machine, or a wide sparse
    -- union of every machine's variables.
    --
    -- If one machine's analysis becomes central, promote its hot paths with
    -- `ADD COLUMN … MATERIALIZED` (metadata only) rather than declaring types.
    data JSON,

    -- Same decomposition, same strictness, same obligations as above.
    part_ref    FixedString(9) MATERIALIZED substring(part_id, 1, 9),
    line_id     FixedString(2) MATERIALIZED substring(part_id, 12, 2),
    produced_on Date           MATERIALIZED makeDate(2000 + toUInt8(substring(part_id, 14, 2)),
                                                     toUInt16(substring(part_id, 16, 3))),  -- editorconfig-checker-disable-line

    -- `part_id` is only third in the sorting key, so genealogy queries need
    -- this bloom filter: high global cardinality, but a part passes a given
    -- machine once, so its values are confined to very few granules.
    INDEX idx_part part_id  TYPE bloom_filter(0.01) GRANULARITY 4,
    INDEX idx_ref  part_ref TYPE bloom_filter(0.01) GRANULARITY 4
)
ENGINE = MergeTree
PARTITION BY toISOYear(saved_at)
-- Process-centric ordering, deliberately the opposite of the general sheet.
-- This table answers "how did station PLC2 behave this week" (SPC, drift,
-- maintenance), which scans machine and time ranges; the general sheet answers
-- "everything about this part". Two access patterns, two tables, two keys — one
-- ORDER BY cannot serve both, hence the bloom filter above for the
-- part-centric case.
ORDER BY (machine_id, saved_at, part_id)
COMMENT 'Operation part sheet — one row per Save request, payload heterogeneous by machine';
