//! Printable documents (receipts & member cards) generated as styled HTML
//! files and opened with the OS default browser for printing.
//! Standard-library only — no extra printer drivers or dependencies.

use std::path::{Path, PathBuf};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn safe_color(c: &str) -> String {
    let t = c.trim();
    if t.starts_with('#') && t.len() >= 4 && t.len() <= 9 && t[1..].chars().all(|ch| ch.is_ascii_hexdigit()) {
        t.to_string()
    } else {
        "#0EA5E9".to_string()
    }
}

fn prints_dir() -> PathBuf {
    crate::db::app_data_dir().join("prints")
}

fn open_file(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = path;
    }
    Ok(())
}

const PAGE_CSS: &str = r#"
  * { font-family: Inter, 'Segoe UI', Arial, sans-serif; box-sizing: border-box; }
  body { margin: 24px; color: #0f172a; }
  .brand { font-size: 22px; font-weight: 800; }
  .muted { color: #64748b; font-size: 13px; }
  table { width: 100%; border-collapse: collapse; margin-top: 16px; font-size: 15px; }
  td { padding: 9px 4px; border-bottom: 1px dashed #cbd5e1; }
  td.k { color: #64748b; width: 42%; }
  .total { font-size: 26px; font-weight: 800; text-align: right; margin-top: 14px; }
  .foot { margin-top: 22px; color: #64748b; font-size: 12px; text-align: center; }
"#;

/// Payment receipt (A5-friendly). Returns the written file path.
pub fn receipt_html(
    gym_name: &str,
    primary_color: &str,
    receipt_no: &str,
    member_name: &str,
    amount_text: &str,
    method: &str,
    date: &str,
) -> Result<PathBuf, String> {
    let dir = prints_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let color = safe_color(primary_color);
    let html = format!(
        r#"<!DOCTYPE html><html lang="fr"><head><meta charset="utf-8"><title>Recu {r}</title>
<style>{css}
  .head {{ border-bottom: 4px solid {color}; padding-bottom: 12px; }}
  .amount {{ color: {color}; }}
</style></head><body>
  <div class="head"><div class="brand">{gym}</div>
  <div class="muted">Recu de paiement / Payment receipt — {r}</div></div>
  <table>
    <tr><td class="k">Membre / Member</td><td>{member}</td></tr>
    <tr><td class="k">Date</td><td>{date}</td></tr>
    <tr><td class="k">Moyen / Method</td><td>{method}</td></tr>
    <tr><td class="k">Reference</td><td>{r}</td></tr>
  </table>
  <div class="total amount">{amount}</div>
  <div class="foot">Merci de votre confiance — Thank you for your trust.<br>GymFlow</div>
</body></html>"#,
        r = esc(receipt_no),
        css = PAGE_CSS,
        color = color,
        gym = esc(gym_name),
        member = esc(member_name),
        date = esc(date),
        method = esc(method),
        amount = esc(amount_text),
    );
    let path = dir.join(format!("receipt-{}.html", receipt_no.replace('/', "-")));
    std::fs::write(&path, html).map_err(|e| e.to_string())?;
    open_file(&path)?;
    Ok(path)
}

/// Member card (credit-card style) with the scannable member code.
pub fn member_card_html(
    gym_name: &str,
    primary_color: &str,
    member_name: &str,
    member_code: &str,
    phone: &str,
    plan_name: &str,
    end_date: &str,
) -> Result<PathBuf, String> {
    let dir = prints_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let color = safe_color(primary_color);
    let safe_code = member_code.replace('/', "-").replace('\\', "-");
    let html = format!(
        r#"<!DOCTYPE html><html lang="fr"><head><meta charset="utf-8"><title>Carte membre</title>
<style>{css}
  .card {{ width: 520px; max-width: 100%; border-radius: 22px; padding: 26px 30px; color: #fff;
           background: linear-gradient(135deg, {color}, #082f49); box-shadow: 0 18px 40px rgba(2,6,23,.35); }}
  .code {{ font-family: ui-monospace, Consolas, monospace; font-size: 34px; font-weight: 800; letter-spacing: 3px;
          background: rgba(255,255,255,.14); border: 1px solid rgba(255,255,255,.35); border-radius: 14px;
          padding: 12px 16px; text-align: center; margin: 18px 0; }}
  .row {{ display: flex; justify-content: space-between; font-size: 14px; padding: 3px 0; }}
  .lbl {{ opacity: .75; }}
</style></head><body>
  <div class="card">
    <div class="brand">{gym}</div>
    <div class="muted" style="color:#bae6fd">CARTE DE MEMBRE / MEMBER CARD</div>
    <div class="code">{code}</div>
    <div class="row"><span class="lbl">Membre / Member</span><b>{member}</b></div>
    <div class="row"><span class="lbl">Telephone</span><span>{phone}</span></div>
    <div class="row"><span class="lbl">Formule / Plan</span><span>{plan}</span></div>
    <div class="row"><span class="lbl">Valide jusqu'au / Valid until</span><span>{end}</span></div>
  </div>
  <p class="foot">Presentez cette carte a l'entree — Show this card at check-in.</p>
</body></html>"#,
        css = PAGE_CSS,
        color = color,
        gym = esc(gym_name),
        code = esc(member_code),
        member = esc(member_name),
        phone = esc(phone),
        plan = esc(plan_name),
        end = esc(end_date),
    );
    let path = dir.join(format!("card-{}.html", safe_code));
    std::fs::write(&path, html).map_err(|e| e.to_string())?;
    open_file(&path)?;
    Ok(path)
}
