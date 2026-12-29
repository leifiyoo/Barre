//! Tells senders of mail that the user needs from senders of newsletters. Both
//! offer to unsubscribe, and leaving the first ones can cost a bill or a code.

use rusqlite::{Connection, params};

use super::StoreError;
use super::line::address_key;

/// Parts of a subject that newsletters do not use, in lower case.
const SUBJECTS: &[&str] = &[
    "invoice",
    "receipt",
    "rechnung",
    "quittung",
    "mahnung",
    "facture",
    "factura",
    "fattura",
    "fatura",
    "factuur",
    "faktura",
    "счет на оплату",
    "счёт на оплату",
    "請求書",
    "領収書",
    "发票",
    "發票",
    "청구서",
    "password",
    "passwort",
    "kennwort",
    "mot de passe",
    "contraseña",
    "wachtwoord",
    "пароль",
    "パスワード",
    "密码",
    "密碼",
    "비밀번호",
    "verification code",
    "security code",
    "sicherheitscode",
    "bestätigungscode",
    "einmalcode",
    "one-time code",
    "security alert",
    "sicherheitswarnung",
    "new sign-in",
    "neue anmeldung",
    "order confirm",
    "bestellbestätigung",
    "versandbestätigung",
    "your order has",
    "has shipped",
    "wurde versendet",
    "booking confirm",
    "buchungsbestätigung",
    "kontoauszug",
    "account statement",
];
/// Addresses before the `@` that only send such mail.
const SENDERS: &[&str] = &[
    "billing",
    "invoice",
    "invoices",
    "rechnung",
    "rechnungen",
    "security",
    "payment",
    "payments",
    "receipts",
    "orders",
    "verify",
];
/// Older subjects say little about what the sender writes today.
const MOST: usize = 50;

/// Whether this sender also sends what must not stop: the user wrote to them or
/// pinned a mail of theirs, they sent a PDF, or a subject or the address says so.
pub(super) fn matters(db: &Connection, address: &str) -> Result<bool, StoreError> {
    let local = address.split('@').next().unwrap_or_default();
    if SENDERS.iter().any(|one| local.eq_ignore_ascii_case(one)) {
        return Ok(true);
    }
    let mut known = db.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM contact WHERE address = ?1)
            OR EXISTS (SELECT 1 FROM message m JOIN placement p ON p.message = m.id
                WHERE m.from_address = ?2 AND p.flagged = 1 AND p.deleted = 0)
            OR EXISTS (SELECT 1 FROM message m JOIN attachment a ON a.message = m.id
                WHERE m.from_address = ?2 AND a.mime = 'application/pdf')",
    )?;
    if known.query_row(params![address_key(address), address], |row| row.get(0))? {
        return Ok(true);
    }
    let mut subjects = db.prepare_cached(&format!(
        "SELECT subject FROM message WHERE from_address = ?1 ORDER BY date DESC LIMIT {MOST}"
    ))?;
    let mut subjects = subjects.query([address])?;
    while let Some(row) = subjects.next()? {
        let subject = row.get::<_, String>(0)?.to_lowercase();
        if SUBJECTS.iter().any(|part| subject.contains(part)) {
            return Ok(true);
        }
    }
    Ok(false)
}
