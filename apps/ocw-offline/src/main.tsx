import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { ThemeProvider } from "./contexts/ThemeContext";
import { RootElementNotFoundError } from "./errors/RootElementNotFoundError";

const rootElement = document.getElementById("root");
if (!rootElement) {
  throw new RootElementNotFoundError();
}

ReactDOM.createRoot(rootElement).render(
  <React.StrictMode>
    <ThemeProvider>
      <App />
    </ThemeProvider>
  </React.StrictMode>,
);
