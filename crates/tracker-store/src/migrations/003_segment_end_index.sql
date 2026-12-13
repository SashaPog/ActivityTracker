-- Task R.0.6: every range query asks for `end_ms > from AND start_ms < to`.
-- With an index on the start alone, "today" read the whole history. Ordered
-- by the end, it reads only what is newer than `from`; `start_ms` is in the
-- index so rows past `to` are skipped without reading them.
CREATE INDEX seg_layer_end ON segments(layer, end_ms, start_ms);
