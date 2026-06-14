import React from "react";
import ReactDOM from "react-dom/client";
import App from "@/App";
import { CapturePopup } from "@/capture/CapturePopup";
import "@/index.css";

// The dedicated always-on-top `capture` window loads the same bundle with
// `?window=capture` (see tauri.conf.json) and renders ONLY the popup surface,
// while the main window renders the full app shell.
const isCaptureWindow =
  new URLSearchParams(window.location.search).get("window") === "capture";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isCaptureWindow ? <CapturePopup /> : <App />}</React.StrictMode>
);
