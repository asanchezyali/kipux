/* Capa de proyectos: vista global, switcher (popover) y modal "Nuevo proyecto" */
const { useState: useStateP } = React;

/* ---------- helpers ---------- */
function MemberStack({ ids, size = 24 }) {
  const D = window.DATA;
  const ppl = ids.map(id => D.people.find(p => p.id === id)).filter(Boolean);
  return (
    <div style={{ display: "flex" }}>
      {ppl.map((m, i) => <div key={m.id} style={{ marginLeft: i ? -7 : 0 }}><Avatar m={m} size={size} /></div>)}
    </div>
  );
}
const ROLE_LABEL = { owner: "Propietaria", editor: "Editor", viewer: "Lector" };

/* ======================= PANTALLA: PROYECTOS (global) ======================= */
function ProjectsScreen({ current, setCurrent, go, openNew }) {
  const D = window.DATA;
  const totalNet = D.projects.reduce((s, p) => s + p.balance, 0);
  const totalSpent = D.projects.reduce((s, p) => s + p.spent, 0);
  const totalBudget = D.projects.reduce((s, p) => s + p.budget, 0);

  return (
    <div className="screen-enter" style={{ display: "flex", flexDirection: "column", gap: "var(--gap)" }}>
      <div style={{ display: "flex", alignItems: "flex-end", justifyContent: "space-between", gap: 16 }}>
        <div>
          <div className="eyebrow" style={{ marginBottom: 8 }}>Vista global · {D.projects.length} proyectos</div>
          <div style={{ fontSize: 24, fontWeight: 600, letterSpacing: "-0.02em" }}>Tus proyectos</div>
        </div>
        <button className="btn btn-white" onClick={openNew}>+ Nuevo proyecto</button>
      </div>

      {/* aggregate KPIs */}
      <div style={{ display: "grid", gridTemplateColumns: "repeat(3,1fr)", gap: "var(--gap)" }}>
        <Kpi label="Patrimonio total" value={D.fmtK(totalNet)} delta="todos los proyectos" deltaGood spark={[22, 23, 24.5, 25, 25.8, 26.4]} />
        <Kpi label="Gasto del mes" value={D.fmt(totalSpent)} delta={`${Math.round(totalSpent / totalBudget * 100)}% del presupuesto`} deltaGood spark={[8, 9, 7.5, 8.5, 9.2, 9]} sparkColor="var(--c-amber)" />
        <Kpi label="Personas" value={String(D.people.length)} delta="en 3 proyectos" deltaGood spark={[1, 2, 2, 3, 3, 3]} sparkColor="var(--c-violet)" />
      </div>

      {/* project cards */}
      <div style={{ display: "grid", gridTemplateColumns: "repeat(2,1fr)", gap: "var(--gap)" }}>
        {D.projects.map(p => {
          const pct = Math.round(p.spent / p.budget * 100);
          const active = p.id === current;
          return (
            <button key={p.id} onClick={() => { setCurrent(p.id); go("dash"); }} className="card" style={{
              padding: "var(--pad-card)", textAlign: "left", cursor: "pointer", border: `1px solid ${active ? "var(--line-3)" : "var(--line)"}`,
              background: "var(--surface-1)", transition: "border-color .15s, transform .05s" }}
              onMouseEnter={e => e.currentTarget.style.borderColor = "var(--line-3)"}
              onMouseLeave={e => e.currentTarget.style.borderColor = active ? "var(--line-3)" : "var(--line)"}>
              <div style={{ display: "flex", alignItems: "center", gap: 13, marginBottom: 18 }}>
                <div style={{ width: 44, height: 44, borderRadius: 12, display: "grid", placeItems: "center", fontSize: 22,
                  background: `color-mix(in oklab, ${p.color} 20%, var(--surface-2))`, border: `1px solid color-mix(in oklab, ${p.color} 34%, transparent)` }}>{p.icon}</div>
                <div style={{ flex: 1 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    <span style={{ fontSize: 16, fontWeight: 600 }}>{p.name}</span>
                    {active && <Chip color="var(--accent)">Activo</Chip>}
                  </div>
                  <div style={{ fontSize: 11.5, color: "var(--tx-2)", marginTop: 3 }}>{p.currency} · {ROLE_LABEL[p.role]}</div>
                </div>
                <MemberStack ids={p.memberIds} />
              </div>

              <div style={{ display: "flex", alignItems: "flex-end", justifyContent: "space-between", marginBottom: 14 }}>
                <div>
                  <div className="eyebrow" style={{ marginBottom: 6 }}>Balance</div>
                  <div className="num" style={{ fontSize: 24, fontWeight: 600, letterSpacing: "-0.02em" }}>{D.fmt(p.balance)}</div>
                </div>
                <Sparkline data={p.spark} color={p.deltaGood ? "var(--pos)" : "var(--neg)"} w={96} h={34} />
              </div>

              <div style={{ display: "flex", justifyContent: "space-between", fontSize: 11.5, color: "var(--tx-2)", marginBottom: 7 }}>
                <span>Presupuesto del mes</span><span className="num" style={{ color: pct > 100 ? "var(--neg)" : "var(--tx-1)" }}>{pct}%</span>
              </div>
              <Progress pct={pct} color={p.color} />
            </button>
          );
        })}

        {/* create card */}
        <button onClick={openNew} style={{ minHeight: 220, borderRadius: "var(--r)", border: "1.5px dashed var(--line-2)",
          background: "transparent", cursor: "pointer", color: "var(--tx-2)", display: "flex", flexDirection: "column",
          alignItems: "center", justifyContent: "center", gap: 12, transition: "border-color .15s, color .15s" }}
          onMouseEnter={e => { e.currentTarget.style.borderColor = "var(--accent)"; e.currentTarget.style.color = "var(--tx-0)"; }}
          onMouseLeave={e => { e.currentTarget.style.borderColor = "var(--line-2)"; e.currentTarget.style.color = "var(--tx-2)"; }}>
          <div style={{ width: 44, height: 44, borderRadius: 12, border: "1px solid var(--line-2)", display: "grid", placeItems: "center", fontSize: 24, fontWeight: 300 }}>+</div>
          <div style={{ fontSize: 14, fontWeight: 600 }}>Crear proyecto</div>
          <div style={{ fontSize: 12, maxWidth: 200, textAlign: "center", lineHeight: 1.4 }}>Hogar, un viaje, un negocio… cada uno con sus cuentas y colaboradores.</div>
        </button>
      </div>
    </div>
  );
}

/* ======================= POPOVER: SWITCHER ======================= */
function ProjectSwitcher({ current, setCurrent, go, openNew, onClose }) {
  const D = window.DATA;
  return (
    <>
      <div onClick={onClose} style={{ position: "fixed", inset: 0, zIndex: 25 }} />
      <div className="card screen-enter" style={{ position: "absolute", top: 60, left: 12, width: 256, zIndex: 26, padding: 8,
        background: "var(--surface-2)", boxShadow: "0 20px 60px -20px rgba(0,0,0,0.9)" }}>
        <div className="eyebrow" style={{ padding: "8px 10px 6px" }}>Cambiar de proyecto</div>
        {D.projects.map(p => {
          const active = p.id === current;
          return (
            <button key={p.id} onClick={() => { setCurrent(p.id); go("dash"); onClose(); }} style={{
              width: "100%", display: "flex", alignItems: "center", gap: 11, padding: "9px 10px", borderRadius: "var(--r-sm)",
              background: active ? "var(--surface-3)" : "transparent", border: "none", cursor: "pointer", color: "var(--tx-0)", textAlign: "left" }}
              onMouseEnter={e => { if (!active) e.currentTarget.style.background = "var(--surface-1)"; }}
              onMouseLeave={e => { if (!active) e.currentTarget.style.background = "transparent"; }}>
              <div style={{ width: 30, height: 30, borderRadius: 9, display: "grid", placeItems: "center", fontSize: 15,
                background: `color-mix(in oklab, ${p.color} 22%, var(--surface-3))` }}>{p.icon}</div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ fontSize: 13, fontWeight: 600 }}>{p.name}</div>
                <div className="num" style={{ fontSize: 10.5, color: "var(--tx-2)", marginTop: 2 }}>{D.fmt(p.balance)}</div>
              </div>
              {active && <span style={{ color: "var(--accent)", fontSize: 13 }}>✓</span>}
            </button>
          );
        })}
        <div style={{ height: 1, background: "var(--line)", margin: "6px 4px" }} />
        <button onClick={() => { openNew(); onClose(); }} style={{ width: "100%", display: "flex", alignItems: "center", gap: 11, padding: "9px 10px",
          borderRadius: "var(--r-sm)", background: "transparent", border: "none", cursor: "pointer", color: "var(--tx-0)" }}
          onMouseEnter={e => e.currentTarget.style.background = "var(--surface-1)"}
          onMouseLeave={e => e.currentTarget.style.background = "transparent"}>
          <div style={{ width: 30, height: 30, borderRadius: 9, display: "grid", placeItems: "center", fontSize: 18, fontWeight: 300, border: "1px solid var(--line-2)" }}>+</div>
          <span style={{ fontSize: 13, fontWeight: 600 }}>Crear proyecto</span>
        </button>
        <button onClick={() => { go("projects"); onClose(); }} style={{ width: "100%", padding: "9px 10px", borderRadius: "var(--r-sm)",
          background: "transparent", border: "none", cursor: "pointer", color: "var(--tx-2)", fontSize: 12.5, textAlign: "left", fontWeight: 600 }}
          onMouseEnter={e => e.currentTarget.style.background = "var(--surface-1)"}
          onMouseLeave={e => e.currentTarget.style.background = "transparent"}>
          Ver todos los proyectos →
        </button>
      </div>
    </>
  );
}

/* ======================= MODAL: NUEVO PROYECTO ======================= */
const PROJ_ICONS = ["🏠", "✈️", "👤", "🚗", "💍", "🏢", "🎓", "🐶"];
const PROJ_TEMPLATES = [
  { k: "blank", t: "En blanco", d: "Empieza de cero" },
  { k: "home", t: "Hogar", d: "Categorías del día a día" },
  { k: "trip", t: "Viaje", d: "Gastos compartidos + splits" },
];

function NewProjectModal({ onClose }) {
  const D = window.DATA;
  const [name, setName] = useStateP("");
  const [icon, setIcon] = useStateP("🏠");
  const [color, setColor] = useStateP("var(--c-violet)");
  const [tpl, setTpl] = useStateP("home");
  const [currency, setCurrency] = useStateP("COP");
  const colors = ["var(--c-violet)", "var(--c-blue)", "var(--c-teal)", "var(--c-amber)", "var(--c-pink)", "var(--accent)"];

  const inputStyle = { background: "var(--surface-0)", color: "var(--tx-0)", border: "1px solid var(--line)",
    borderRadius: 9, padding: "11px 13px", fontSize: 14, fontFamily: "var(--font-ui)", outline: "none", width: "100%" };

  return (
    <div onClick={onClose} style={{ position: "absolute", inset: 0, background: "rgba(0,0,0,0.6)", backdropFilter: "blur(4px)",
      display: "grid", placeItems: "center", zIndex: 45, padding: 30 }}>
      <div onClick={e => e.stopPropagation()} className="card screen-enter" style={{ width: 500, background: "var(--surface-1)", overflow: "hidden" }}>
        <div style={{ padding: "18px 22px", borderBottom: "1px solid var(--line)", display: "flex", justifyContent: "space-between", alignItems: "center" }}>
          <div>
            <div className="eyebrow" style={{ marginBottom: 6 }}>Nuevo</div>
            <span style={{ fontSize: 17, fontWeight: 600 }}>Crear proyecto</span>
          </div>
          <button onClick={onClose} className="btn btn-icon btn-ghost">✕</button>
        </div>

        <div className="scroll" style={{ padding: 22, display: "flex", flexDirection: "column", gap: 18, maxHeight: 560, overflowY: "auto" }}>
          {/* icon + name */}
          <div style={{ display: "flex", gap: 14, alignItems: "center" }}>
            <div style={{ width: 54, height: 54, borderRadius: 14, flex: "none", display: "grid", placeItems: "center", fontSize: 26,
              background: `color-mix(in oklab, ${color} 22%, var(--surface-2))`, border: `1px solid color-mix(in oklab, ${color} 36%, transparent)` }}>{icon}</div>
            <div style={{ flex: 1 }}>
              <span className="eyebrow" style={{ display: "block", marginBottom: 7 }}>Nombre</span>
              <input value={name} onChange={e => setName(e.target.value)} placeholder="ej. Apartamento, Boda, Negocio…" style={inputStyle} />
            </div>
          </div>

          {/* icon picker */}
          <div>
            <span className="eyebrow" style={{ display: "block", marginBottom: 9 }}>Icono</span>
            <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
              {PROJ_ICONS.map(ic => (
                <button key={ic} onClick={() => setIcon(ic)} style={{ width: 40, height: 40, borderRadius: 10, fontSize: 19, cursor: "pointer",
                  background: icon === ic ? "var(--surface-3)" : "var(--surface-0)", border: `1px solid ${icon === ic ? "var(--line-3)" : "var(--line)"}` }}>{ic}</button>
              ))}
            </div>
          </div>

          {/* color */}
          <div>
            <span className="eyebrow" style={{ display: "block", marginBottom: 9 }}>Color</span>
            <div style={{ display: "flex", gap: 10 }}>
              {colors.map(c => (
                <button key={c} onClick={() => setColor(c)} style={{ width: 30, height: 30, borderRadius: "50%", cursor: "pointer",
                  background: c, border: color === c ? "2px solid var(--tx-0)" : "2px solid transparent", outline: color === c ? "1px solid var(--tx-0)" : "none", outlineOffset: 2 }} />
              ))}
            </div>
          </div>

          {/* currency + template */}
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 }}>
            <div>
              <span className="eyebrow" style={{ display: "block", marginBottom: 7 }}>Moneda base</span>
              <select value={currency} onChange={e => setCurrency(e.target.value)} style={{ ...inputStyle, cursor: "pointer" }}>
                <option value="COP">COP · Peso colombiano</option>
                <option value="USD">USD · Dólar</option>
                <option value="EUR">EUR · Euro</option>
                <option value="MXN">MXN · Peso mexicano</option>
              </select>
            </div>
            <div>
              <span className="eyebrow" style={{ display: "block", marginBottom: 7 }}>Plantilla</span>
              <select value={tpl} onChange={e => setTpl(e.target.value)} style={{ ...inputStyle, cursor: "pointer" }}>
                {PROJ_TEMPLATES.map(t => <option key={t.k} value={t.k}>{t.t} — {t.d}</option>)}
              </select>
            </div>
          </div>

          {/* invite */}
          <div>
            <span className="eyebrow" style={{ display: "block", marginBottom: 9 }}>Invitar colaboradores</span>
            <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap" }}>
              <span className="chip" style={{ paddingRight: 6 }}>📧 andres@mail.com · Editor <span style={{ color: "var(--tx-3)", marginLeft: 4, cursor: "pointer" }}>✕</span></span>
              <input placeholder="email + Enter" style={{ ...inputStyle, width: "auto", flex: 1, minWidth: 140, padding: "8px 12px", fontSize: 13 }} />
            </div>
            <div style={{ fontSize: 11.5, color: "var(--tx-2)", marginTop: 8 }}>Cada quien con su rol: propietario, editor o lector.</div>
          </div>
        </div>

        <div style={{ padding: "16px 22px", borderTop: "1px solid var(--line)", display: "flex", gap: 10, justifyContent: "flex-end", alignItems: "center" }}>
          <button onClick={onClose} className="btn btn-ghost">Cancelar</button>
          <button onClick={onClose} className="btn btn-white">Crear proyecto</button>
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { ProjectsScreen, ProjectSwitcher, NewProjectModal, MemberStack });
