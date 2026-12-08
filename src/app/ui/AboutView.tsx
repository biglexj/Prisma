import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Icon } from "../../shared/ui/Icon";
import { useScrollRestoration } from "../../shared/useScrollRestoration";
import { useAppVersion } from "../../shared/useAppVersion";
import { APP_AUTHOR, APP_BUILD_NAME } from "../../shared/version";
import { isNewerVersion } from "../../shared/semver";
import {
  checkForAppUpdate,
  type AppUpdateInfo,
} from "../../shared/appUpdate";
import {
  ECOSYSTEM_APPS,
  countInstalledEcosystemApps,
  resolveEcosystemStatus,
  type EcosystemApp,
  type EcosystemAppState,
} from "../../shared/ecosystemApps";
import { fetchEcosystemAppStates, launchEcosystemApp } from "../../shared/ecosystemService";
import { EcosystemAppCard } from "../../shared/ui/EcosystemAppCard";
import "./about-view.css";

const APP_ICON_SRC = "/icon/icon.png";
const APP_ICON_FALLBACK = "/icon.png";
const DONATION_DIRECT_URL = "https://www.biglexj.com/donaciones";
const BUY_ME_A_COFFEE_URL = "https://buymeacoffee.com/biglexj";
const GITHUB_URL = "https://github.com/biglexj";
const PROJECT_REPO_URL = "https://github.com/biglexj/Prisma";
const MORE_APPS_URL = "https://www.biglexj.com/desarrollo";

/** Fases de la comprobación de actualizaciones. */
type UpdatePhase =
  | { phase: "idle" }
  | { phase: "checking" }
  | { phase: "up-to-date"; latestVersion: string; source: string }
  | { phase: "update-available"; latest: AppUpdateInfo }
  | { phase: "error"; message: string };

export function AboutView() {
  useScrollRestoration("view:about");
  const version = useAppVersion();
  const [update, setUpdate] = useState<UpdatePhase>({ phase: "idle" });
  const [updateToast, setUpdateToast] = useState<string | null>(null);
  const [ecosystemStates, setEcosystemStates] = useState<Record<string, EcosystemAppState>>({});
  const [launchingAppId, setLaunchingAppId] = useState<string | null>(null);

  const openExternal = (url: string) => {
    void invoke("open_external_url", { url }).catch(() => {
      window.open(url, "_blank");
    });
  };

  // Detección del ecosistema: qué aplicaciones hay instaladas en este equipo.
  useEffect(() => {
    let active = true;
    void fetchEcosystemAppStates()
      .then((states) => {
        if (active) setEcosystemStates(states);
      })
      .catch((err) => console.error("Error al detectar las apps del ecosistema:", err));
    return () => {
      active = false;
    };
  }, []);

  const handleCheckUpdates = async () => {
    setUpdate({ phase: "checking" });
    setUpdateToast(null);
    try {
      const outcome = await checkForAppUpdate({ currentVersion: version });
      switch (outcome.kind) {
        case "update-available":
          setUpdate({ phase: "update-available", latest: outcome.latest });
          break;
        case "up-to-date": {
          const isAhead = import.meta.env.DEV && isNewerVersion(version, outcome.latestVersion);
          setUpdate({
            phase: "up-to-date",
            latestVersion: outcome.latestVersion,
            source: outcome.source === "aurora" ? "Aurora" : "GitHub",
          });
          if (!isAhead) {
            setUpdateToast("No se han encontrado actualizaciones");
            window.setTimeout(() => setUpdateToast(null), 4000);
          }
          break;
        }
        case "failed":
          setUpdate({ phase: "error", message: outcome.message });
          break;
      }
    } catch (error) {
      console.error("Error al comprobar actualizaciones:", error);
      setUpdate({
        phase: "error",
        message: "No se pudo comprobar si hay actualizaciones. Revisa tu conexión e inténtalo de nuevo.",
      });
    }
  };

  // Cuántas apps del ecosistema hay instaladas en este equipo.
  const installedEcosystemCount = useMemo(
    () => countInstalledEcosystemApps(ECOSYSTEM_APPS, ecosystemStates),
    [ecosystemStates],
  );

  // Abre una app del ecosistema: si está instalada, se lanza; si no, su ficha.
  const handleEcosystemApp = async (app: EcosystemApp) => {
    setLaunchingAppId(app.id);
    try {
      await launchEcosystemApp(app, ecosystemStates[app.id]);
    } catch (error) {
      console.error(`No se pudo abrir ${app.name}:`, error);
    } finally {
      setLaunchingAppId(null);
    }
  };

  // ── Contenido del banner de estado, según la fase ──
  const banner = (() => {
    switch (update.phase) {
      case "idle":
        return {
          icon: "sparkles" as const,
          title: "Actualizaciones",
          detail: `Versión instalada · v${version} (Windows 64-bit)`,
        };
      case "checking":
        return {
          icon: "refresh" as const,
          title: "Actualizaciones",
          detail: "Buscando actualizaciones…",
        };
      case "up-to-date": {
        const isAhead = import.meta.env.DEV && isNewerVersion(version, update.latestVersion);
        return {
          icon: "check" as const,
          title: "Actualizaciones",
          detail: isAhead
            ? `Versión de desarrollo · publicada v${update.latestVersion}`
            : "No se han encontrado actualizaciones",
        };
      }
      case "update-available":
        return {
          icon: "download" as const,
          title: "Actualizaciones",
          detail: `v${update.latest.version} disponible · ${update.latest.notesExcerpt || "fuente oficial"}`,
        };
      case "error":
        return {
          icon: "info" as const,
          title: "No se pudo comprobar",
          detail: update.message,
        };
    }
  })();

  const latest = update.phase === "update-available" ? update.latest : null;

  return (
    <section className="about-view-page">
      {updateToast && (
        <div className="synapse-toast-container" role="status" aria-live="polite">
          <div className="synapse-toast-icon">
            <Icon name="check" />
          </div>
          <div className="synapse-toast-body">
            <span className="synapse-toast-title">{updateToast}</span>
          </div>
        </div>
      )}
      {/* ── Hero ── */}
      <div className="about-hero-card">
        <div className="about-hero-content">
          <div className="about-hero-brand">
            <div className="about-app-icon-wrap">
              <img
                src={APP_ICON_SRC}
                alt="Prisma Logo"
                className="about-app-icon"
                onError={(e) => {
                  const target = e.currentTarget;
                  if (!target.src.endsWith(APP_ICON_FALLBACK)) {
                    target.src = APP_ICON_FALLBACK;
                  }
                }}
              />
            </div>
            <div className="about-hero-text">
              <div className="about-title-row">
                <h2>Prisma</h2>
                <span className="about-version-badge">v{version}</span>
                <span className="about-release-tag">{APP_BUILD_NAME}</span>
              </div>
              <p className="about-tagline">
                Estación multimedia local-first para Windows: captura y graba la pantalla con anotaciones,
                recorta vídeo sin recodificar y guarda todo en tu bóveda flotante.
              </p>
              <div className="about-meta-chips">
                <span className="about-chip">Licencia MIT</span>
                <span className="about-chip">Autor: {APP_AUTHOR} (2026)</span>
                <span className="about-chip">Local-First · Sin nube obligatoria</span>
                <span className="about-chip">Captura • Grabación de vídeo • Recorte</span>
                <span className="about-chip">Escalado por IA • ElyX, JPEG XL, AVIF</span>
              </div>
            </div>
          </div>

          {/* Estado de versión y comprobación de actualizaciones */}
          <div className={`about-update-banner is-${update.phase}`}>
            <div className="about-update-info">
              <div className="about-update-icon-bubble">
                <Icon name={banner.icon} className={update.phase === "checking" ? "spinning-icon" : ""} />
              </div>
              <div className="about-update-text">
                <strong>{banner.title}</strong>
                <p title={banner.detail}>{banner.detail}</p>
              </div>
            </div>

            <div className="about-update-actions">
              {latest ? (
                <>
                  {latest.downloadUrl && (
                    <button
                      className="filled-button about-update-download-btn"
                      onClick={() => openExternal(latest.downloadUrl!)}
                      title={`Descargar el instalador ${latest.assetName ?? ""}`.trim()}
                    >
                      <Icon name="download" />
                      <span>Descargar {latest.version}</span>
                    </button>
                  )}
                  {latest.releasePageUrl && (
                    <button
                      className="about-update-notes-btn"
                      onClick={() => openExternal(latest.releasePageUrl!)}
                      title="Ver las notas de la versión"
                    >
                      <Icon name="file-text" />
                      <span>Notas</span>
                    </button>
                  )}
                </>
              ) : (
                <button
                  className="filled-button about-check-update-btn"
                  disabled={update.phase === "checking"}
                  onClick={() => void handleCheckUpdates()}
                >
                  <Icon name="refresh" className={update.phase === "checking" ? "spinning-icon" : ""} />
                  <span>{update.phase === "checking" ? "Buscando…" : update.phase === "error" ? "Reintentar" : "Buscar actualizaciones"}</span>
                </button>
              )}
            </div>
          </div>
        </div>
      </div>

      {/* ── Tira de tecnologías a todo el ancho ── */}
      <div className="about-tech-strip">
        <div className="about-tech-strip-head">
          <div className="about-card-icon-wrap is-info">
            <Icon name="info" />
          </div>
          <div>
            <h3>Arquitectura y Tecnologías</h3>
            <p>El núcleo nativo y la interfaz que sostienen Prisma {version}.</p>
          </div>
        </div>

        <div className="about-tech-badges">
          <div className="about-tech-item">
            <strong>Tauri v2 + Rust</strong>
            <span>Núcleo nativo, IPC de ultra-baja latencia y decodificadores propios</span>
          </div>
          <div className="about-tech-item">
            <strong>React 19 + TypeScript</strong>
            <span>Interfaz reactiva de alta fluidez con tipado estricto</span>
          </div>
          <div className="about-tech-item">
            <strong>Material 3 Expressive</strong>
            <span>Lenguaje visual con temas propios y dieciséis barras de progreso</span>
          </div>
          <div className="about-tech-item">
            <strong>FFmpeg + GDIGRAB</strong>
            <span>Grabación de vídeo, recorte sin recodificar y conversión multiformato</span>
          </div>
          <div className="about-tech-item">
            <strong>MPV Native Engine</strong>
            <span>Reproducción de audio y vídeo acelerada por hardware</span>
          </div>
          <div className="about-tech-item">
            <strong>Decodificadores propios</strong>
            <span>ElyX, JPEG XL y AVIF en Rust, sin depender de códecs del sistema</span>
          </div>
        </div>
      </div>

      {/* ── Fila inferior: apoyo y ecosistema ── */}
      <div className="about-sections-grid">
        <div className="about-card about-donations-card">
          <div className="about-card-header">
            <div className="about-card-icon-wrap is-heart">
              <Icon name="heart" />
            </div>
            <div>
              <h3>Apoyo y Donaciones Oficiales</h3>
              <p>Contribuye al desarrollo independiente y continuo de Prisma.</p>
            </div>
          </div>

          <p className="about-card-description">
            Prisma es software libre y de código abierto, sin publicidad y sin rastreo. Tu apoyo directo
            permite seguir construyendo herramientas de alta calidad para creadores y entusiastas del
            contenido multimedia.
          </p>

          <div className="about-donation-buttons">
            <button
              className="about-donation-btn is-direct"
              onClick={() => openExternal(DONATION_DIRECT_URL)}
            >
              <Icon name="heart" />
              <div className="about-btn-text">
                <strong>Donaciones oficiales</strong>
                <span>Yape, Plin, Transferencias</span>
              </div>
              <Icon name="external-link" className="about-ext-icon" />
            </button>

            <button
              className="about-donation-btn is-coffee"
              onClick={() => openExternal(BUY_ME_A_COFFEE_URL)}
            >
              <Icon name="coffee" />
              <div className="about-btn-text">
                <strong>Buy Me a Coffee</strong>
                <span>Apoyo internacional</span>
              </div>
              <Icon name="external-link" className="about-ext-icon" />
            </button>

          </div>

          <div className="about-community-links">
            <button onClick={() => openExternal("https://biglexj.com/desarrollo/prisma")}>
              <svg viewBox="-18 0 120 120" width="14" height="14" fill="currentColor" aria-hidden="true">
                <path d="M17,4.887C20.09,3.103 23.91,3.103 27,4.887L73.5,31.734C78.753,34.767 82,40.39 82,46.456L82,79.381C82,82.236 80.472,84.882 78,86.309L54.25,100.021C54.022,100.153 53.763,100.222 53.5,100.222C52.677,100.222 52,99.545 52,98.722L52,60.928C52,56.646 49.708,52.677 46,50.536L5.5,27.153C3.337,25.904 2,23.589 2,21.091L2,19.321C2,15.752 3.91,12.444 7,10.66L17,4.887Z" />
                <path d="M43.5,72.38C43.956,72.116 44.473,71.978 45,71.978C46.646,71.978 48,73.332 48,74.978L48,97.552C48,100.05 46.663,102.366 44.5,103.614L22.913,116.078C20.819,117.286 18.444,117.922 16.027,117.922C8.47,117.922 2.252,111.704 2.252,104.147C2.252,99.233 4.882,94.677 9.138,92.219L43.5,72.38Z" />
                <path d="M2,40.488C2,39.281 2.993,38.288 4.2,38.288C4.586,38.288 4.966,38.39 5.3,38.583L26.167,50.631C29.773,52.712 32.002,56.572 32.002,60.736C32.002,64.9 29.773,68.76 26.167,70.841L5.3,82.889C4.966,83.082 4.586,83.184 4.2,83.184C2.993,83.184 2,82.191 2,80.984L2,40.488Z" />
              </svg>
              biglexj.com
            </button>
            <button onClick={() => openExternal(GITHUB_URL)}><Icon name="github" />@biglexj</button>
            <button onClick={() => openExternal(PROJECT_REPO_URL)}><Icon name="external-link" />Repositorio</button>
            <button onClick={() => openExternal(`${PROJECT_REPO_URL}/issues`)}><Icon name="bug" />Reportar un problema</button>
          </div>

          <details className="about-license"><summary><Icon name="shield" />Licencia e información técnica</summary><p>Prisma {version} · Licencia MIT · biglexj. Interfaz React y TypeScript; núcleo Rust con Tauri.</p></details>

          <p className="about-card-footer">Licencia MIT · Código abierto · Sin publicidad ni rastreo</p>
        </div>

        <div className="about-card about-ecosystem-card">
          <div className="about-card-header">
            <div className="about-card-icon-wrap is-ecosystem">
              <Icon name="layers" />
            </div>
            <div>
              <h3>Ecosistema biglexj</h3>
              <p>Lo que tienes instalado en este equipo, a un clic.</p>
            </div>
            <span className="about-eco-count-badge">
              {installedEcosystemCount} de {ECOSYSTEM_APPS.length}
            </span>
          </div>

          <p className="about-card-description">
            Prisma forma parte del ecosistema unificado de biglexj. Aquí se detectan las aplicaciones
            instaladas al instante: <strong>Aurora Synapse</strong> como orquestador, <strong>Super
            Gallery</strong> para Android, compartiendo la misma biblioteca visual y el lenguaje Material 3.
          </p>

          {/* Aplicaciones del ecosistema detectadas en este equipo */}
          <div className="about-eco-grid">
            {ECOSYSTEM_APPS.map((app) => {
              const appState = ecosystemStates[app.id];
              const appStatus = resolveEcosystemStatus(app, appState);

              return (
                <EcosystemAppCard
                  key={app.id}
                  app={app}
                  state={appState}
                  status={appStatus}
                  compact
                  busy={launchingAppId === app.id}
                  onPrimary={(target) => void handleEcosystemApp(target)}
                />
              );
            })}
          </div>

          <div className="about-quick-links">
            <button className="about-link-row" onClick={() => openExternal(MORE_APPS_URL)}>
              <div className="about-link-left">
                <Icon name="layout" />
                <span>Más aplicaciones</span>
              </div>
              <Icon name="external-link" />
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
