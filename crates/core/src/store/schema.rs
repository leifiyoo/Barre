/// One entry for each version of the database. Released entries never change:
/// a later version adds a new one at the end.
/// web.de counts since then, and mail through Apple's relay counts for who is
/// behind it, so what was noted about it no longer holds.
const RELAYED: &str = r"
UPDATE message SET proven = NULL WHERE proven = 0
    OR from_address LIKE '%\_at\_%@icloud.com' ESCAPE '\'
    OR from_address LIKE '%@privaterelay.appleid.com';
";

pub(super) const VERSIONS: &[&str] = &[
    MAIL,
    TRIES,
    LOST,
    USER,
    WRITING,
    RECIPIENTS,
    FACES,
    LISTS,
    ATTACHMENTS,
    SNOOZE,
    MUTED,
    PLANNED,
    FOLLOWUP,
    LOGO,
    REPROVE,
    REPROVE,
    RELAYED,
    PREVIEWS,
    SUMMARIES,
    LOGO_WIDTH,
];

/// The line of the AI for the list, and when it was asked for.
const SUMMARIES: &str = "
ALTER TABLE message ADD COLUMN summary TEXT;
ALTER TABLE message ADD COLUMN summarized INTEGER;
CREATE INDEX message_summarized ON message(summarized) WHERE summarized IS NOT NULL;
";

/// `AUTOINCREMENT` keeps an id from being used twice. The files of messages are
/// named by it, so an old file could otherwise turn up under a new message.
const MAIL: &str = "
CREATE TABLE setting(
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL
) WITHOUT ROWID;

CREATE TABLE account(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    address TEXT NOT NULL,
    name TEXT NOT NULL,
    sender_name TEXT NOT NULL,
    signature TEXT NOT NULL,
    aliases TEXT NOT NULL,
    keep_offline TEXT NOT NULL,
    notify INTEGER NOT NULL,
    servers TEXT NOT NULL,
    synced INTEGER NOT NULL DEFAULT 0
);

-- Without a row the account is signed out.
CREATE TABLE login(
    account INTEGER PRIMARY KEY REFERENCES account ON DELETE CASCADE,
    kind TEXT NOT NULL,
    user TEXT NOT NULL,
    secret BLOB NOT NULL
);

CREATE TABLE folder(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES account ON DELETE CASCADE,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    role TEXT,
    position INTEGER NOT NULL,
    uid_validity INTEGER NOT NULL DEFAULT 0,
    uid_next INTEGER NOT NULL DEFAULT 0,
    modseq INTEGER,
    UNIQUE(account, path)
);

CREATE TABLE message(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES account ON DELETE CASCADE,
    -- The same for the same mail in every folder.
    key BLOB NOT NULL,
    thread INTEGER NOT NULL,
    message_id TEXT,
    from_name TEXT NOT NULL,
    from_address TEXT NOT NULL,
    subject TEXT NOT NULL,
    preview TEXT NOT NULL DEFAULT '',
    date INTEGER NOT NULL,
    size INTEGER NOT NULL,
    attachments INTEGER NOT NULL DEFAULT 0,
    UNIQUE(account, key)
);
CREATE INDEX message_thread ON message(thread);
CREATE INDEX message_sender ON message(from_address, date);
CREATE INDEX message_by_id ON message(account, message_id);

-- The conversation of each message id that was seen or mentioned.
CREATE TABLE mention(
    account INTEGER NOT NULL REFERENCES account ON DELETE CASCADE,
    name TEXT NOT NULL,
    thread INTEGER NOT NULL,
    PRIMARY KEY(account, name)
) WITHOUT ROWID;
CREATE INDEX mention_thread ON mention(thread);

-- Where a message is, and its flags there.
CREATE TABLE placement(
    folder INTEGER NOT NULL REFERENCES folder ON DELETE CASCADE,
    uid INTEGER NOT NULL,
    message INTEGER NOT NULL REFERENCES message ON DELETE CASCADE,
    date INTEGER NOT NULL,
    seen INTEGER NOT NULL,
    flagged INTEGER NOT NULL,
    answered INTEGER NOT NULL,
    draft INTEGER NOT NULL,
    deleted INTEGER NOT NULL,
    PRIMARY KEY(folder, uid)
) WITHOUT ROWID;
CREATE INDEX placement_message ON placement(message);
CREATE INDEX placement_date ON placement(folder, deleted, date, message, seen, flagged);
CREATE INDEX placement_unread ON placement(folder) WHERE seen = 0 AND deleted = 0;
CREATE INDEX placement_flagged ON placement(date) WHERE flagged = 1 AND deleted = 0;

-- Whether the whole message is stored. The message itself is a file.
CREATE TABLE body(
    message INTEGER PRIMARY KEY REFERENCES message ON DELETE CASCADE,
    -- Why it cannot be read. NULL if it can.
    problem TEXT
);

-- Whom the user wrote to.
CREATE TABLE contact(
    message INTEGER NOT NULL REFERENCES message ON DELETE CASCADE,
    address TEXT NOT NULL,
    -- Both without what makes two look alike but differ.
    address_look TEXT NOT NULL,
    name_look TEXT NOT NULL,
    PRIMARY KEY(message, address)
) WITHOUT ROWID;
CREATE INDEX contact_address ON contact(address);
CREATE INDEX contact_address_look ON contact(address_look);
CREATE INDEX contact_name_look ON contact(name_look);

CREATE VIRTUAL TABLE message_search USING fts5(
    sender, subject, text, tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3'
);
CREATE TRIGGER message_gone AFTER DELETE ON message BEGIN
    DELETE FROM message_search WHERE rowid = old.id;
END;
";

/// How often the whole message was asked for in the background.
const TRIES: &str = "
ALTER TABLE message ADD COLUMN tries INTEGER NOT NULL DEFAULT 0;
CREATE INDEX message_tries ON message(tries) WHERE tries > 0;
";

/// Whether the last sync saw the message in no folder.
const LOST: &str = "
ALTER TABLE message ADD COLUMN lost INTEGER NOT NULL DEFAULT 0;
";

/// The user name stays when the user signs out.
const USER: &str = "
ALTER TABLE account ADD COLUMN user TEXT NOT NULL DEFAULT '';
UPDATE account SET user = coalesce((SELECT user FROM login WHERE account = account.id), address);
";

/// What the user wrote and did, and the server does not know yet.
const WRITING: &str = "
-- Made of the headers and the size as the server sent them. NULL for a mail
-- that Barre wrote itself and no server has confirmed.
ALTER TABLE message ADD COLUMN content BLOB;
ALTER TABLE contact ADD COLUMN name TEXT NOT NULL DEFAULT '';

-- A change to one message in one folder.
CREATE TABLE action(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message INTEGER NOT NULL REFERENCES message ON DELETE CASCADE,
    folder INTEGER NOT NULL REFERENCES folder ON DELETE CASCADE,
    kind TEXT NOT NULL,
    is_on INTEGER NOT NULL DEFAULT 1,
    target INTEGER REFERENCES folder ON DELETE CASCADE,
    due INTEGER NOT NULL DEFAULT 0,
    -- 0 waits, 1 the server was asked and has not answered, 2 it was asked and
    -- the connection ended.
    doing INTEGER NOT NULL DEFAULT 0,
    -- How often the connection ended meanwhile.
    tries INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX action_message ON action(message);
CREATE INDEX action_folder ON action(folder);

-- What a mail of the user has besides its file.
CREATE TABLE written(
    message INTEGER PRIMARY KEY REFERENCES message ON DELETE CASCADE,
    -- All recipients as they were typed.
    people TEXT NOT NULL
);

CREATE TABLE outgoing(
    message INTEGER PRIMARY KEY REFERENCES message ON DELETE CASCADE,
    state TEXT NOT NULL,
    -- The address it is sent from.
    sender TEXT NOT NULL,
    due INTEGER NOT NULL,
    -- How often the server put it off.
    tries INTEGER NOT NULL DEFAULT 0,
    -- How often the server could not be reached.
    offline INTEGER NOT NULL DEFAULT 0,
    -- 1 once the server may have got the text.
    started INTEGER NOT NULL DEFAULT 0,
    reason TEXT NOT NULL DEFAULT '',
    -- The draft that goes when this is sent.
    replaces INTEGER REFERENCES message ON DELETE SET NULL,
    answers INTEGER REFERENCES message ON DELETE SET NULL
);
";

/// The search also knows the recipients. Those of older mails that the user did
/// not write come when the message is read again.
const RECIPIENTS: &str = "
DROP TRIGGER message_gone;
ALTER TABLE message_search RENAME TO search_before;
CREATE VIRTUAL TABLE message_search USING fts5(
    sender, recipients, subject, text,
    tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3'
);
INSERT INTO message_search(rowid, sender, recipients, subject, text)
    SELECT rowid, sender, coalesce((
        SELECT group_concat(name || ' ' || address, ' ') FROM contact
        WHERE message = search_before.rowid
    ), ''), subject, text FROM search_before;
DROP TABLE search_before;
CREATE TRIGGER message_gone AFTER DELETE ON message BEGIN
    DELETE FROM message_search WHERE rowid = old.id;
END;
";

/// The pictures of companies, and whose mail may have one.
const FACES: &str = "
-- 1 if the provider found that the sender is who it says, 0 if not. NULL if
-- nobody looked yet.
ALTER TABLE message ADD COLUMN proven INTEGER;

CREATE TABLE face(
    -- Such as `shop.co.uk`, for all addresses below it.
    site TEXT PRIMARY KEY,
    -- Pixels, four bytes each. NULL if the site has no picture.
    picture BLOB,
    -- When it was asked for.
    asked INTEGER NOT NULL
);
";

/// Which mails can be unsubscribed from, and what the user left.
const LISTS: &str = "
-- How to leave the list, as JSON. Empty if the mail names none, NULL if nobody
-- looked yet.
ALTER TABLE message ADD COLUMN list TEXT;
CREATE INDEX message_list ON message(from_address) WHERE list <> '';

CREATE TABLE left_list(
    account INTEGER NOT NULL REFERENCES account ON DELETE CASCADE,
    address TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY(account, address)
) WITHOUT ROWID;
";

/// What is attached, for the list of all files. Messages that were stored before
/// are read when the list is shown.
const ATTACHMENTS: &str = "
CREATE TABLE attachment(
    message INTEGER NOT NULL REFERENCES message ON DELETE CASCADE,
    part INTEGER NOT NULL,
    name TEXT NOT NULL,
    mime TEXT NOT NULL,
    size INTEGER NOT NULL,
    PRIMARY KEY(message, part)
) WITHOUT ROWID;
";

/// Mail that the user put away. `woke` is when it came back, and sorts the inbox.
const SNOOZE: &str = "
CREATE TABLE snooze(
    message INTEGER PRIMARY KEY REFERENCES message ON DELETE CASCADE,
    due INTEGER NOT NULL,
    woke INTEGER
);
";

/// Conversations that are not announced. Only Barre knows of them.
const MUTED: &str = "
CREATE TABLE muted(
    thread INTEGER PRIMARY KEY,
    account INTEGER NOT NULL REFERENCES account ON DELETE CASCADE
);
";

/// The time that the user chose to send a mail at, 0 if none. `due` moves on
/// when a try fails, this stays.
const PLANNED: &str = "
ALTER TABLE outgoing ADD COLUMN planned INTEGER NOT NULL DEFAULT 0;
";

/// Sent mail that asks to be reminded if nobody answers. `due` is set once it
/// was sent, `woke` once the reminder shows.
const FOLLOWUP: &str = "
CREATE TABLE followup(
    message INTEGER PRIMARY KEY REFERENCES message ON DELETE CASCADE,
    days INTEGER NOT NULL,
    due INTEGER,
    woke INTEGER
);
";

/// The picture of a signature.
const LOGO: &str = "ALTER TABLE account ADD COLUMN logo BLOB;";

/// How wide the user wants it, or nothing for the usual width.
const LOGO_WIDTH: &str = "ALTER TABLE account ADD COLUMN logo_width INTEGER;";

/// A signature of the sender counts now too, so the mails that had no proof are
/// looked at again.
const REPROVE: &str = "UPDATE message SET proven = NULL WHERE proven = 0;";

/// Previews are made of what the mail shows now, so the stored mails are read
/// again. A mail that is stored from now on starts with `old` as 0.
const PREVIEWS: &str = r"
ALTER TABLE body ADD COLUMN old INTEGER NOT NULL DEFAULT 0;
UPDATE body SET old = 1 WHERE problem IS NULL;
";
