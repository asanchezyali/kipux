/* Mobile PWA view: home + entrada rápida (sheet) + voz */
const { useState: useStateM, useEffect: useEffectM } = React;

function Phone() {
  const D = window.DATA;
  const [sheet, setSheet] = useStateM(null); // null | 'add' | 'voice' | 'projects'
  const [tab, setTab] = useStateM("home");
  const [proj, setProj] = useStateM(D.projects[0]);

  return (
    <div style={{ position: "relative", width: "100%", height: "100%", background: "var(--bg)", overflow: "hidden",
      display: "flex", flexDirection: "column", fontSize: 14 }}>
      {/* status bar */}
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "12px 22px 6px", fontSize: 13, fontWeight: 600 }}>
        <span className="num">9:41</span>
        <span style={{ display: "flex", gap: 6, fontSize: 12, color: "var(--tx-1)" }}>
          <span>●●●</span><span>📶</span><span>100%</span>
        </span>
      </div>

      {/* header */}
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "8px 18px 14px" }}>
        <button onClick={() => setSheet("projects")} style={{ display: "flex", alignItems: "center", gap: 9, background: "none", border: "none", color: "var(--tx-0)", cursor: "pointer" }}>
          <div style={{ width: 30, height: 30, borderRadius: 9, background: `color-mix(in oklab, ${proj.color} 22%, var(--surface-2))`,
            display: "grid", placeItems: "center", fontSize: 15 }}>{proj.icon}</div>
          <div style={{ textAlign: "left" }}>
            <div style={{ fontSize: 14, fontWeight: 600, lineHeight: 1 }}>{proj.name}</div>
            <div style={{ fontSize: 10.5, color: "var(--tx-2)", marginTop: 2 }}>{proj.memberIds.length} {proj.memberIds.length === 1 ? "persona" : "personas"} ▾</div>
          </div>
        </button>
        <div style={{ display: "flex", gap: 8 }}>
          {proj.memberIds.map(id => D.people.find(p => p.id === id)).filter(Boolean).map(m => <Avatar key={m.id} m={m} size={28} />)}
        </div>
      </div>

      {/* scroll body */}
      <div className="scroll" style={{ flex: 1, overflowY: "auto", padding: "0 18px 110px" }}>
        {/* balance hero */}
        <div className="card" style={{ padding: 20, marginBottom: 14, background: "linear-gradient(160deg, var(--surface-2), var(--surface-1))" }}>
          <div className="eyebrow" style={{ marginBottom: 10 }}>Balance del proyecto</div>
          <div className="num" style={{ fontSize: 32, fontWeight: 600, letterSpacing: "-0.02em" }}>{D.fmt(proj.balance)}</div>
          <div style={{ display: "flex", gap: 18, marginTop: 16 }}>
            <div style={{ flex: 1 }}>
              <div style={{ fontSize: 10.5, color: "var(--tx-2)" }}>Ingresos</div>
              <div className="num pos" style={{ fontSize: 14, fontWeight: 600, marginTop: 3 }}>+{D.fmt(4650000)}</div>
            </div>
            <div style={{ flex: 1, borderLeft: "1px solid var(--line)", paddingLeft: 16 }}>
              <div style={{ fontSize: 10.5, color: "var(--tx-2)" }}>Gastos</div>
              <div className="num neg" style={{ fontSize: 14, fontWeight: 600, marginTop: 3 }}>{D.fmt(2640000)}</div>
            </div>
          </div>
        </div>

        {/* mini budget alert */}
        <div className="card" style={{ padding: 14, marginBottom: 14, display: "flex", gap: 11, alignItems: "center",
          borderColor: "color-mix(in oklab, var(--neg) 30%, var(--line))" }}>
          <div style={{ fontSize: 18 }}>⚠️</div>
          <div style={{ flex: 1, fontSize: 12, color: "var(--tx-1)", lineHeight: 1.4 }}>
            <b style={{ color: "var(--tx-0)" }}>Ocio</b> al 112% del presupuesto este mes.
          </div>
        </div>

        {/* recent */}
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", margin: "4px 2px 8px" }}>
          <span className="eyebrow">Recientes</span>
          <span style={{ fontSize: 11.5, color: "var(--tx-2)" }}>Ver todo</span>
        </div>
        <div className="card" style={{ padding: "4px 14px" }}>
          {D.tx.slice(0, 7).map((t, i) => {
            const a = D.accounts.find(x => x.id === t.acc);
            return (
              <div key={t.id} style={{ display: "flex", alignItems: "center", gap: 11, padding: "11px 0",
                borderBottom: i === 6 ? "none" : "1px solid var(--line)" }}>
                <CatDot cat={t.cat} size={32} />
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ fontSize: 13, fontWeight: 500, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{t.desc}</div>
                  <div style={{ fontSize: 10.5, color: "var(--tx-2)", marginTop: 2, display: "flex", gap: 6, alignItems: "center" }}>
                    {a.icon} {a.name}{t.flag && <FlagBadge flag={t.flag} />}
                  </div>
                </div>
                <Money n={t.amount} className="" />
              </div>
            );
          })}
        </div>
      </div>

      {/* FAB cluster */}
      <div style={{ position: "absolute", right: 18, bottom: 88, display: "flex", flexDirection: "column", gap: 12, alignItems: "center" }}>
        <button onClick={() => setSheet("voice")} className="btn" style={{ width: 48, height: 48, borderRadius: "50%", padding: 0,
          background: "var(--surface-3)", border: "1px solid var(--line-2)", fontSize: 19, boxShadow: "0 8px 24px -8px rgba(0,0,0,0.8)" }}>🎙</button>
        <button onClick={() => setSheet("add")} className="btn" style={{ width: 60, height: 60, borderRadius: "50%", padding: 0,
          background: "var(--accent)", color: "var(--accent-ink)", fontSize: 28, fontWeight: 400, boxShadow: "0 10px 30px -6px color-mix(in oklab, var(--accent) 60%, transparent)" }}>+</button>
      </div>

      {/* bottom nav */}
      <div style={{ position: "absolute", bottom: 0, left: 0, right: 0, height: 70, background: "color-mix(in oklab, var(--surface-0) 92%, transparent)",
        backdropFilter: "blur(12px)", borderTop: "1px solid var(--line)", display: "flex", padding: "0 8px 14px", alignItems: "center" }}>
        {[["home", "◧", "Inicio"], ["tx", "≣", "Movimientos"], ["chart", "◔", "Métricas"], ["inv", "↗", "Inversiones"]].map(([k, ic, lbl]) => (
          <button key={k} onClick={() => setTab(k)} style={{ flex: 1, background: "none", border: "none", cursor: "pointer",
            display: "flex", flexDirection: "column", alignItems: "center", gap: 4, color: tab === k ? "var(--tx-0)" : "var(--tx-3)" }}>
            <span style={{ fontSize: 18 }}>{ic}</span>
            <span style={{ fontSize: 9.5, fontWeight: 600 }}>{lbl}</span>
          </button>
        ))}
      </div>

      {sheet === "add" && <AddSheet onClose={() => setSheet(null)} />}
      {sheet === "voice" && <VoiceSheet onClose={() => setSheet(null)} />}
      {sheet === "projects" && <ProjectSheet current={proj} onPick={p => { setProj(p); setSheet(null); }} onClose={() => setSheet(null)} />}
    </div>
  );
}

/* ---------- entrada rápida (sheet) ---------- */
function AddSheet({ onClose }) {
  const D = window.DATA;
  const [amount, setAmount] = useStateM("38.000");
  const [cat, setCat] = useStateM("restaurant");
  const [acc, setAcc] = useStateM("a3");
  const keys = ["1","2","3","4","5","6","7","8","9",".","0","⌫"];

  return (
    <div onClick={onClose} style={{ position: "absolute", inset: 0, background: "rgba(0,0,0,0.55)", zIndex: 30, display: "flex", alignItems: "flex-end" }}>
      <div onClick={e => e.stopPropagation()} className="screen-enter" style={{ width: "100%", background: "var(--surface-1)",
        borderRadius: "20px 20px 0 0", borderTop: "1px solid var(--line-2)", padding: "10px 18px 22px", maxHeight: "94%", overflowY: "auto" }}>
        <div style={{ width: 38, height: 4, borderRadius: 99, background: "var(--line-3)", margin: "0 auto 16px" }} />
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 18 }}>
          <span style={{ fontSize: 16, fontWeight: 600 }}>Nuevo gasto</span>
          <button onClick={onClose} style={{ background: "none", border: "none", color: "var(--tx-2)", fontSize: 18, cursor: "pointer" }}>✕</button>
        </div>

        {/* amount */}
        <div style={{ textAlign: "center", margin: "8px 0 18px" }}>
          <div className="num" style={{ fontSize: 44, fontWeight: 600, letterSpacing: "-0.02em" }}>
            <span style={{ color: "var(--tx-3)" }}>$</span>{amount}
          </div>
          <div style={{ fontSize: 11.5, color: "var(--tx-2)", marginTop: 4 }}>COP · Hogar</div>
        </div>

        {/* categories */}
        <div style={{ display: "flex", gap: 9, overflowX: "auto", paddingBottom: 6, marginBottom: 14 }}>
          {Object.entries(D.cats).filter(([k]) => k !== "ingreso").map(([k, c]) => (
            <button key={k} onClick={() => setCat(k)} style={{ flex: "none", display: "flex", flexDirection: "column", alignItems: "center", gap: 6,
              background: "none", border: "none", cursor: "pointer", opacity: cat === k ? 1 : 0.5, transition: "opacity .15s" }}>
              <div style={{ width: 46, height: 46, borderRadius: 13, display: "grid", placeItems: "center", fontSize: 21,
                background: `color-mix(in oklab, ${c.color} ${cat === k ? 24 : 14}%, var(--surface-2))`,
                border: `1.5px solid ${cat === k ? c.color : "transparent"}` }}>{c.icon}</div>
              <span style={{ fontSize: 10, color: "var(--tx-1)" }}>{c.name}</span>
            </button>
          ))}
        </div>

        {/* account pills */}
        <div style={{ display: "flex", gap: 8, marginBottom: 16, flexWrap: "wrap" }}>
          {D.accounts.map(a => (
            <button key={a.id} onClick={() => setAcc(a.id)} className="chip" style={{ cursor: "pointer",
              borderColor: acc === a.id ? "var(--line-3)" : "var(--line)", background: acc === a.id ? "var(--surface-3)" : "transparent",
              color: acc === a.id ? "var(--tx-0)" : "var(--tx-2)" }}>{a.icon} {a.name}</button>
          ))}
        </div>

        {/* keypad */}
        <div style={{ display: "grid", gridTemplateColumns: "repeat(3,1fr)", gap: 8, marginBottom: 14 }}>
          {keys.map(k => (
            <button key={k} onClick={() => {
              if (k === "⌫") setAmount(a => a.length > 1 ? a.slice(0, -1) : "0");
              else setAmount(a => (a === "0" ? "" : a) + k);
            }} style={{ padding: "13px 0", borderRadius: 11, background: "var(--surface-2)", border: "1px solid var(--line)",
              color: "var(--tx-0)", fontSize: 19, fontFamily: "var(--font-num)", cursor: "pointer" }}>{k}</button>
          ))}
        </div>

        <button onClick={onClose} className="btn btn-accent" style={{ width: "100%", padding: "14px", fontSize: 15 }}>Guardar gasto</button>
      </div>
    </div>
  );
}

/* ---------- voz (sheet) ---------- */
function VoiceSheet({ onClose }) {
  const D = window.DATA;
  const [phase, setPhase] = useStateM("listening"); // listening | result
  useEffectM(() => {
    const t = setTimeout(() => setPhase("result"), 2600);
    return () => clearTimeout(t);
  }, []);

  return (
    <div onClick={onClose} style={{ position: "absolute", inset: 0, background: "rgba(0,0,0,0.6)", backdropFilter: "blur(3px)", zIndex: 30, display: "flex", alignItems: "flex-end" }}>
      <div onClick={e => e.stopPropagation()} className="screen-enter" style={{ width: "100%", background: "var(--surface-1)",
        borderRadius: "20px 20px 0 0", borderTop: "1px solid var(--line-2)", padding: "10px 20px 24px" }}>
        <div style={{ width: 38, height: 4, borderRadius: 99, background: "var(--line-3)", margin: "0 auto 18px" }} />

        {phase === "listening" ? (
          <div style={{ textAlign: "center", padding: "20px 0 28px" }}>
            <div style={{ position: "relative", width: 92, height: 92, margin: "0 auto 22px" }}>
              <div className="pulse" style={{ position: "absolute", inset: 0, borderRadius: "50%", background: "var(--accent-soft)" }} />
              <div style={{ position: "absolute", inset: 16, borderRadius: "50%", background: "var(--accent)", display: "grid", placeItems: "center", fontSize: 30 }}>🎙</div>
            </div>
            <div style={{ fontSize: 17, fontWeight: 600 }}>Escuchando…</div>
            <div style={{ display: "flex", gap: 3, justifyContent: "center", marginTop: 16, height: 28, alignItems: "center" }}>
              {Array.from({ length: 22 }).map((_, i) => (
                <span key={i} className="wave" style={{ width: 3, borderRadius: 9, background: "var(--accent)", animationDelay: `${i * 0.06}s` }} />
              ))}
            </div>
            <div style={{ fontSize: 12.5, color: "var(--tx-2)", marginTop: 18, fontStyle: "italic" }}>"Gasté treinta y ocho mil en almuerzo"</div>
          </div>
        ) : (
          <div className="screen-enter">
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 4 }}>
              <span style={{ fontSize: 16, fontWeight: 600 }}>Confirma el gasto</span>
              <button onClick={onClose} style={{ background: "none", border: "none", color: "var(--tx-2)", fontSize: 18, cursor: "pointer" }}>✕</button>
            </div>
            <div style={{ fontSize: 12, color: "var(--tx-2)", marginBottom: 16 }}>Revisa antes de guardar — nunca guardamos directo desde voz.</div>

            <div className="card" style={{ padding: 16, background: "var(--surface-0)", marginBottom: 14 }}>
              <div style={{ fontSize: 12.5, color: "var(--tx-1)", fontStyle: "italic", paddingBottom: 12, marginBottom: 12, borderBottom: "1px solid var(--line)" }}>
                🎙 "Gasté treinta y ocho mil en almuerzo"
              </div>
              {[["Monto", <span className="num" style={{ fontWeight: 600 }}>$38.000</span>], ["Categoría", <span>🍽 Restaurantes</span>], ["Cuenta", <span>👛 Efectivo</span>], ["Fecha", <span className="num">Hoy</span>]].map(([l, v], i) => (
                <div key={i} style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "8px 0", fontSize: 13.5 }}>
                  <span style={{ color: "var(--tx-2)", fontSize: 12.5 }}>{l}</span>
                  <span style={{ display: "flex", alignItems: "center", gap: 6 }}>{v}<span style={{ color: "var(--tx-3)", fontSize: 11 }}>✎</span></span>
                </div>
              ))}
            </div>
            <div style={{ display: "flex", gap: 10 }}>
              <button onClick={() => setPhase("listening")} className="btn btn-ghost" style={{ flex: 1, padding: 13 }}>Repetir</button>
              <button onClick={onClose} className="btn btn-accent" style={{ flex: 2, padding: 13, fontSize: 14.5 }}>Guardar gasto</button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

/* ---------- switcher de proyectos (sheet) ---------- */
function ProjectSheet({ current, onPick, onClose }) {
  const D = window.DATA;
  const [mode, setMode] = useStateM("list"); // list | create
  const [name, setName] = useStateM("");
  const [icon, setIcon] = useStateM("🏠");
  const icons = ["🏠", "✈️", "👤", "🚗", "💍", "🏢"];

  return (
    <div onClick={onClose} style={{ position: "absolute", inset: 0, background: "rgba(0,0,0,0.55)", zIndex: 30, display: "flex", alignItems: "flex-end" }}>
      <div onClick={e => e.stopPropagation()} className="screen-enter" style={{ width: "100%", background: "var(--surface-1)",
        borderRadius: "20px 20px 0 0", borderTop: "1px solid var(--line-2)", padding: "10px 18px 22px", maxHeight: "92%", overflowY: "auto" }}>
        <div style={{ width: 38, height: 4, borderRadius: 99, background: "var(--line-3)", margin: "0 auto 16px" }} />

        {mode === "list" ? (
          <>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 14 }}>
              <span style={{ fontSize: 16, fontWeight: 600 }}>Proyectos</span>
              <button onClick={onClose} style={{ background: "none", border: "none", color: "var(--tx-2)", fontSize: 18, cursor: "pointer" }}>✕</button>
            </div>
            <div style={{ display: "flex", flexDirection: "column", gap: 8, marginBottom: 12 }}>
              {D.projects.map(p => {
                const active = p.id === current.id;
                return (
                  <button key={p.id} onClick={() => onPick(p)} style={{ display: "flex", alignItems: "center", gap: 12, padding: 12,
                    borderRadius: "var(--r-sm)", background: active ? "var(--surface-3)" : "var(--surface-0)",
                    border: `1px solid ${active ? "var(--line-3)" : "var(--line)"}`, cursor: "pointer", color: "var(--tx-0)", textAlign: "left" }}>
                    <div style={{ width: 38, height: 38, borderRadius: 11, display: "grid", placeItems: "center", fontSize: 18,
                      background: `color-mix(in oklab, ${p.color} 22%, var(--surface-2))` }}>{p.icon}</div>
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div style={{ fontSize: 14, fontWeight: 600 }}>{p.name}</div>
                      <div className="num" style={{ fontSize: 11, color: "var(--tx-2)", marginTop: 2 }}>{D.fmt(p.balance)} · {p.memberIds.length} {p.memberIds.length === 1 ? "persona" : "personas"}</div>
                    </div>
                    {active && <span style={{ color: "var(--accent)", fontSize: 15 }}>✓</span>}
                  </button>
                );
              })}
            </div>
            <button onClick={() => setMode("create")} className="btn btn-ghost" style={{ width: "100%", padding: 13 }}>+ Crear proyecto</button>
          </>
        ) : (
          <>
            <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 18 }}>
              <button onClick={() => setMode("list")} style={{ background: "none", border: "none", color: "var(--tx-2)", fontSize: 18, cursor: "pointer" }}>←</button>
              <span style={{ fontSize: 16, fontWeight: 600 }}>Nuevo proyecto</span>
            </div>
            <div style={{ display: "flex", gap: 12, alignItems: "center", marginBottom: 18 }}>
              <div style={{ width: 50, height: 50, borderRadius: 13, flex: "none", display: "grid", placeItems: "center", fontSize: 24,
                background: "color-mix(in oklab, var(--c-violet) 20%, var(--surface-2))" }}>{icon}</div>
              <input value={name} onChange={e => setName(e.target.value)} placeholder="Nombre del proyecto" style={{ flex: 1,
                background: "var(--surface-0)", color: "var(--tx-0)", border: "1px solid var(--line)", borderRadius: 10, padding: "12px 13px",
                fontSize: 15, fontFamily: "var(--font-ui)", outline: "none" }} />
            </div>
            <div style={{ display: "flex", gap: 8, marginBottom: 22, flexWrap: "wrap" }}>
              {icons.map(ic => (
                <button key={ic} onClick={() => setIcon(ic)} style={{ width: 44, height: 44, borderRadius: 11, fontSize: 20, cursor: "pointer",
                  background: icon === ic ? "var(--surface-3)" : "var(--surface-0)", border: `1px solid ${icon === ic ? "var(--line-3)" : "var(--line)"}` }}>{ic}</button>
              ))}
            </div>
            <button onClick={onClose} className="btn btn-accent" style={{ width: "100%", padding: 14, fontSize: 15 }}>Crear proyecto</button>
          </>
        )}
      </div>
    </div>
  );
}

Object.assign(window, { Phone });
