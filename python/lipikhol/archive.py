"""Opt-in local SQLite search index and reviewed correction pairs."""
import json
import sqlite3


class Archive:
    """Use as a context manager. Pages are keyed by source hash and page number."""
    def __init__(self, path):
        self.db = sqlite3.connect(path)
        self.db.executescript("""
        CREATE TABLE IF NOT EXISTS pages(
            id INTEGER PRIMARY KEY, sha TEXT, page INTEGER, source TEXT,
            original TEXT, text TEXT, verified INTEGER DEFAULT 0, UNIQUE(sha,page));
        CREATE VIRTUAL TABLE IF NOT EXISTS idx USING fts5(text, tokenize='unicode61 categories ''L* N* Co M*''');
        CREATE TRIGGER IF NOT EXISTS idx_insert AFTER INSERT ON pages BEGIN
            INSERT INTO idx(rowid,text) VALUES(new.id,new.text);
        END;
        CREATE TRIGGER IF NOT EXISTS idx_update AFTER UPDATE OF text ON pages BEGIN
            UPDATE idx SET text=new.text WHERE rowid=old.id;
        END;
        CREATE TRIGGER IF NOT EXISTS idx_delete AFTER DELETE ON pages BEGIN
            DELETE FROM idx WHERE rowid=old.id;
        END;
        """)

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.db.close()

    def add(self, source, report):
        """Re-importing the identical source never overwrites manual work."""
        with self.db:
            self.db.executemany(
                "INSERT OR IGNORE INTO pages(sha,page,source,original,text) VALUES(?,?,?,?,?)",
                ((report["sha256"], p["number"], str(source), p.get("original", p["text"]), p["text"])
                 for p in report["pages"]))

    def search(self, query, limit=25):
        """Literal phrase search with FTS5 ranking."""
        phrase = '"' + query.replace('"', '""') + '"'
        rows = self.db.execute("""SELECT p.sha,p.page,p.source,p.text,p.verified
            FROM idx JOIN pages p ON p.id=idx.rowid WHERE idx MATCH ?
            ORDER BY rank LIMIT ?""", (phrase, max(0, min(1000, limit))))
        return [dict(zip(("sha256", "page", "source", "text", "verified"), row)) for row in rows]

    def verify(self, sha256, page, text):
        with self.db:
            result = self.db.execute("UPDATE pages SET verified=1,text=? WHERE sha=? AND page=?",
                                     (text, sha256, page))
            if not result.rowcount:
                raise KeyError((sha256, page))

    def remove(self, sha256):
        with self.db:
            self.db.execute("DELETE FROM pages WHERE sha=?", (sha256,))

    def pairs(self):
        """Yield only human-verified examples with real changes."""
        for sha, page, before, after in self.db.execute(
            "SELECT sha,page,original,text FROM pages WHERE verified=1 AND original<>text ORDER BY id"
        ):
            yield {"sha256": sha, "page": page, "input": before, "output": after}

    def export(self, path):
        with open(path, "w", encoding="utf8") as out:
            for pair in self.pairs():
                out.write(json.dumps(pair, ensure_ascii=False) + "\n")
