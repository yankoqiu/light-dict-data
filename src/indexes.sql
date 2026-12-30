CREATE INDEX by_word ON entry(normalized);
CREATE INDEX by_form ON form(surface);
CREATE INDEX by_entry ON form(entry_id,relation);
CREATE INDEX by_term ON zh_term(term);
