/* Main app: desktop shell + sidebar nav, side-by-side phone, modals, tweaks, scaling */
const { useState: useStateA, useEffect: useEffectA, useRef: useRefA } = React;

const TWEAK_DEFAULTS = /*EDITMODE-BEGIN*/{
  "accent": "#69d58c",
  "density": "regular",
  "radius": 14,
  "numFont": "mono"
}/*EDITMODE-END*/;

const NAV = [
  { k: "dash", icon: "◧", label: "Dashboard" },
  { k: "tx", icon: "≣", label: "Transacciones" },
  { k: "budgets", icon: "◔", label: "Presupuestos" },
  { k: "investments", icon: "↗", label: "Inversiones" },
];
const NAV_MUTED = [
  { icon: "👛", label: "Cuentas" },
  { icon: "🎯", label: "Metas de ahorro" },
  { icon: "📸", label: "Recibos" },
  { icon: "↻", label: "Recurrentes" },
  { icon: "📊", label: "Reportes" },
];

function App() {
  const [t, setTweak] = useTweaks(TWEAK_DEFAULTS);
  const [screen, setScreen] = useStateA("dash");
  const [quick, setQuick] = useStateA(false);
  const [review, setReview] = useStateA(false);
  const [currentProject, setCurrentProject] = useStateA("p1");
  const [switcherOpen, setSwitcherOpen] = useStateA(false);
  const [newProject, setNewProject] = useStateA(false);
  const proj = DATA.projects.find(p => p.id === currentProject);

  // apply tweaks to root
  useEffectA(() => {
    const r = document.documentElement;
    r.style.setProperty("--accent", t.accent);
    r.style.setProperty("--r", t.radius + "px");
    r.dataset.density = t.density;
    r.style.setProperty("--font-num", t.numFont === "mono"
      ? '"Geist Mono","JetBrains Mono",ui-monospace,monospace'
      : 'var(--font-ui)');
    // derive accent ink (dark) for contrast
    r.style.setProperty("--accent-ink", "#06140c");
  }, [t]);

  // scale stage
  const STAGE_W = 1612, STAGE_H = 824;
  const wrapRef = useRefA(null);
  const [scale, setScale] = useStateA(1);
  useEffectA(() => {
    const fit = () => {
      const pad = 48;
      const s = Math.min((window.innerWidth - pad) / STAGE_W, (window.innerHeight - pad) / STAGE_H, 1);
      setScale(s);
    };
    fit();
    window.addEventListener("resize", fit);
    return () => window.removeEventListener("resize", fit);
  }, []);

  const renderScreen = () => {
    switch (screen) {
      case "dash": return <Dashboard go={setScreen} projectName={proj.name} />;
      case "tx": return <Transactions openQuick={() => setQuick(true)} />;
      case "budgets": return <Budgets />;
      case "investments": return <Investments openReview={() => setReview(true)} />;
      case "projects": return <ProjectsScreen current={currentProject} setCurrent={setCurrentProject} go={setScreen} openNew={() => setNewProject(true)} />;
      default: return <Dashboard go={setScreen} projectName={proj.name} />;
    }
  };

  return (
    <div style={{ width: "100vw", height: "100vh", background: "var(--bg)", overflow: "hidden", display: "grid", placeItems: "center" }}>
      <div ref={wrapRef} style={{ width: STAGE_W * scale, height: STAGE_H * scale }}>
        <div style={{ width: STAGE_W, height: STAGE_H, transform: `scale(${scale})`, transformOrigin: "top left", display: "flex", gap: 40, alignItems: "center" }}>

          {/* ===== DESKTOP WINDOW ===== */}
          <div style={{ width: 1180, height: 824, borderRadius: 16, overflow: "hidden", border: "1px solid var(--line-2)", position: "relative",
            background: "var(--surface-0)", display: "flex", flexDirection: "column", boxShadow: "0 40px 120px -40px rgba(0,0,0,0.9)" }}>
            {/* chrome */}
            <div style={{ height: 42, flex: "none", display: "flex", alignItems: "center", gap: 14, padding: "0 16px",
              borderBottom: "1px solid var(--line)", background: "var(--surface-1)" }}>
              <div style={{ display: "flex", gap: 7 }}>
                {["#ff5f57", "#febc2e", "#28c840"].map(c => <span key={c} style={{ width: 11, height: 11, borderRadius: "50%", background: c }} />)}
              </div>
              <div style={{ flex: 1, display: "flex", justifyContent: "center" }}>
                <div className="num" style={{ background: "var(--surface-0)", border: "1px solid var(--line)", borderRadius: 7, padding: "4px 14px",
                  fontSize: 11.5, color: "var(--tx-2)" }}>🔒 finanzas.app/proyectos/hogar</div>
              </div>
              <div style={{ width: 50 }} />
            </div>

            {/* body: sidebar + content */}
            <div style={{ flex: 1, display: "flex", minHeight: 0 }}>
              {/* sidebar */}
              <div style={{ width: 230, flex: "none", borderRight: "1px solid var(--line)", background: "var(--surface-1)",
                display: "flex", flexDirection: "column", padding: "16px 12px", position: "relative" }}>
                {/* brand */}
                <button onClick={() => setScreen("projects")} style={{ display: "flex", alignItems: "center", gap: 9, padding: "4px 8px 16px", background: "none", border: "none", cursor: "pointer", color: "var(--tx-0)" }}>
                  <div style={{ width: 26, height: 26, borderRadius: 8, background: "var(--accent)", display: "grid", placeItems: "center",
                    color: "var(--accent-ink)", fontWeight: 800, fontSize: 15 }}>◆</div>
                  <span style={{ fontWeight: 700, fontSize: 15, letterSpacing: "-0.01em" }}>Finanzas</span>
                </button>

                {/* project switcher */}
                <button onClick={() => setSwitcherOpen(o => !o)} style={{ display: "flex", alignItems: "center", gap: 10, padding: "9px 10px", borderRadius: "var(--r-sm)",
                  background: switcherOpen ? "var(--surface-3)" : "var(--surface-2)", border: "1px solid var(--line)", cursor: "pointer", color: "var(--tx-0)", marginBottom: 16 }}>
                  <div style={{ width: 24, height: 24, borderRadius: 7, background: `color-mix(in oklab, ${proj.color} 24%, var(--surface-3))`, display: "grid", placeItems: "center", fontSize: 13 }}>{proj.icon}</div>
                  <div style={{ flex: 1, textAlign: "left", minWidth: 0 }}>
                    <div style={{ fontSize: 13, fontWeight: 600, lineHeight: 1 }}>{proj.name}</div>
                    <div style={{ fontSize: 10, color: "var(--tx-2)", marginTop: 3 }}>Proyecto activo · {proj.currency}</div>
                  </div>
                  <span style={{ color: "var(--tx-2)", fontSize: 11 }}>▾</span>
                </button>
                {switcherOpen && <ProjectSwitcher current={currentProject} setCurrent={setCurrentProject} go={setScreen} openNew={() => setNewProject(true)} onClose={() => setSwitcherOpen(false)} />}

                {/* nav */}
                <div style={{ display: "flex", flexDirection: "column", gap: 2 }}>
                  {NAV.map(n => {
                    const active = screen === n.k;
                    return (
                      <button key={n.k} onClick={() => setScreen(n.k)} style={{
                        display: "flex", alignItems: "center", gap: 11, padding: "9px 10px", borderRadius: "var(--r-sm)",
                        background: active ? "var(--surface-3)" : "transparent", border: "none", cursor: "pointer",
                        color: active ? "var(--tx-0)" : "var(--tx-1)", fontSize: 13, fontWeight: active ? 600 : 500, transition: "background .12s" }}
                        onMouseEnter={e => { if (!active) e.currentTarget.style.background = "var(--surface-2)"; }}
                        onMouseLeave={e => { if (!active) e.currentTarget.style.background = "transparent"; }}>
                        <span style={{ fontSize: 15, width: 18, textAlign: "center", color: active ? "var(--accent)" : "var(--tx-2)" }}>{n.icon}</span>
                        {n.label}
                      </button>
                    );
                  })}
                </div>

                <div style={{ height: 1, background: "var(--line)", margin: "14px 8px" }} />
                <div className="eyebrow" style={{ padding: "0 10px 8px" }}>Gestión</div>
                <div style={{ display: "flex", flexDirection: "column", gap: 2 }}>
                  {NAV_MUTED.map(n => (
                    <button key={n.label} style={{ display: "flex", alignItems: "center", gap: 11, padding: "8px 10px", borderRadius: "var(--r-sm)",
                      background: "transparent", border: "none", cursor: "pointer", color: "var(--tx-2)", fontSize: 12.5, fontWeight: 500 }}
                      onMouseEnter={e => e.currentTarget.style.background = "var(--surface-2)"}
                      onMouseLeave={e => e.currentTarget.style.background = "transparent"}>
                      <span style={{ fontSize: 13, width: 18, textAlign: "center" }}>{n.icon}</span>{n.label}
                    </button>
                  ))}
                </div>

                <div style={{ flex: 1 }} />
                {/* members */}
                <div style={{ borderTop: "1px solid var(--line)", paddingTop: 12, display: "flex", alignItems: "center", gap: 9, padding: "12px 8px 4px" }}>
                  <div style={{ display: "flex" }}>
                    {DATA.members.map((m, i) => <div key={m.id} style={{ marginLeft: i ? -7 : 0 }}><Avatar m={m} size={26} /></div>)}
                  </div>
                  <span style={{ fontSize: 11.5, color: "var(--tx-2)" }}>+ Invitar</span>
                </div>
              </div>

              {/* content */}
              <div className="scroll" style={{ flex: 1, overflowY: "auto", padding: "26px 28px", minWidth: 0, position: "relative" }}>
                {renderScreen()}
                {review && <MonthlyReview onClose={() => setReview(false)} />}
                {quick && <DesktopQuickAdd onClose={() => setQuick(false)} />}
              </div>
            </div>
            {newProject && <NewProjectModal onClose={() => setNewProject(false)} />}
          </div>

          {/* ===== PHONE ===== */}
          <div style={{ width: 392, height: 812, flex: "none", borderRadius: 44, padding: 11, background: "#1a1a1d",
            border: "1px solid var(--line-2)", boxShadow: "0 40px 120px -40px rgba(0,0,0,0.9)" }}>
            <div style={{ position: "relative", width: "100%", height: "100%", borderRadius: 34, overflow: "hidden", background: "var(--bg)" }}>
              {/* notch */}
              <div style={{ position: "absolute", top: 9, left: "50%", transform: "translateX(-50%)", width: 110, height: 26, background: "#000",
                borderRadius: 99, zIndex: 50 }} />
              <Phone />
            </div>
          </div>

        </div>
      </div>

      {/* floating "+" hint on desktop bottom */}
      <button onClick={() => setQuick(true)} title="Entrada rápida"
        style={{ position: "fixed", left: 24, bottom: 24, zIndex: 20 }} className="btn btn-accent">
        + Entrada rápida
      </button>

      {/* TWEAKS */}
      <TweaksPanel>
        <TweakSection label="Marca" />
        <TweakColor label="Acento" value={t.accent}
          options={["#69d58c", "#5b8def", "#9d7af0", "#efa53b", "#ef7272"]}
          onChange={v => setTweak("accent", v)} />
        <TweakSection label="Layout" />
        <TweakRadio label="Densidad" value={t.density} options={["regular", "compact"]}
          onChange={v => setTweak("density", v)} />
        <TweakSlider label="Radio" value={t.radius} min={6} max={22} unit="px"
          onChange={v => setTweak("radius", v)} />
        <TweakRadio label="Números" value={t.numFont} options={["mono", "sans"]}
          onChange={v => setTweak("numFont", v)} />
      </TweaksPanel>
    </div>
  );
}

/* ---------- desktop quick-add modal ---------- */
function DesktopQuickAdd({ onClose }) {
  const D = window.DATA;
  const [cat, setCat] = useStateA("mercado");
  const [acc, setAcc] = useStateA("a2");
  const Field = ({ label, children }) => (
    <div style={{ display: "flex", flexDirection: "column", gap: 7 }}>
      <span className="eyebrow">{label}</span>{children}
    </div>
  );
  const inputStyle = { background: "var(--surface-0)", color: "var(--tx-0)", border: "1px solid var(--line)",
    borderRadius: 9, padding: "10px 12px", fontSize: 14, fontFamily: "var(--font-ui)", outline: "none", width: "100%" };

  return (
    <div onClick={onClose} style={{ position: "absolute", inset: 0, background: "rgba(0,0,0,0.6)", backdropFilter: "blur(4px)",
      display: "grid", placeItems: "center", zIndex: 40, padding: 30 }}>
      <div onClick={e => e.stopPropagation()} className="card screen-enter" style={{ width: 460, background: "var(--surface-1)", overflow: "hidden" }}>
        <div style={{ padding: "18px 22px", borderBottom: "1px solid var(--line)", display: "flex", justifyContent: "space-between", alignItems: "center" }}>
          <span style={{ fontSize: 16, fontWeight: 600 }}>Nueva transacción</span>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <button className="btn btn-ghost" style={{ fontSize: 12, padding: "7px 11px" }}>🎙 Voz</button>
            <button className="btn btn-ghost" style={{ fontSize: 12, padding: "7px 11px" }}>📸 Recibo</button>
            <button onClick={onClose} className="btn btn-icon btn-ghost">✕</button>
          </div>
        </div>
        <div style={{ padding: 22, display: "flex", flexDirection: "column", gap: 16 }}>
          <Field label="Monto">
            <div style={{ display: "flex", alignItems: "center", gap: 8, background: "var(--surface-0)", border: "1px solid var(--line)", borderRadius: 9, padding: "4px 14px" }}>
              <span className="num" style={{ color: "var(--tx-3)", fontSize: 22 }}>$</span>
              <input className="num" defaultValue="184.300" style={{ ...inputStyle, border: "none", background: "transparent", fontSize: 24, fontWeight: 600, padding: "8px 0" }} />
              <span className="chip">COP</span>
            </div>
          </Field>
          <Field label="Concepto"><input style={inputStyle} defaultValue="Éxito — mercado semanal" /></Field>
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 }}>
            <Field label="Categoría">
              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                {Object.entries(D.cats).filter(([k]) => k !== "ingreso").slice(0, 6).map(([k, c]) => (
                  <button key={k} onClick={() => setCat(k)} title={c.name} style={{ width: 38, height: 38, borderRadius: 10, fontSize: 17, cursor: "pointer",
                    background: `color-mix(in oklab, ${c.color} ${cat === k ? 24 : 12}%, var(--surface-2))`,
                    border: `1.5px solid ${cat === k ? c.color : "transparent"}` }}>{c.icon}</button>
                ))}
              </div>
            </Field>
            <Field label="Cuenta">
              <select value={acc} onChange={e => setAcc(e.target.value)} style={{ ...inputStyle, cursor: "pointer" }}>
                {D.accounts.map(a => <option key={a.id} value={a.id}>{a.name}</option>)}
              </select>
            </Field>
          </div>
          <div style={{ display: "flex", justifycontent: "space-between", alignItems: "center", gap: 12, marginTop: 4 }}>
            <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12.5, color: "var(--tx-1)", cursor: "pointer" }}>
              <input type="checkbox" style={{ accentColor: "var(--accent)" }} /> Dividir con Andrés (50/50)
            </label>
          </div>
        </div>
        <div style={{ padding: "16px 22px", borderTop: "1px solid var(--line)", display: "flex", gap: 10, justifyContent: "flex-end" }}>
          <button onClick={onClose} className="btn btn-ghost">Cancelar</button>
          <button onClick={onClose} className="btn btn-white">Guardar transacción</button>
        </div>
      </div>
    </div>
  );
}

ReactDOM.createRoot(document.getElementById("root")).render(<App />);
