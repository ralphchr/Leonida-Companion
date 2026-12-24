import { MotionConfig } from "framer-motion";
import { createRoot } from "react-dom/client";
import App from "./App";
import { Provider } from "./state";
import "./styles.css";

const root = document.getElementById("root");
if (root)
  createRoot(root).render(
    <MotionConfig reducedMotion="user">
      <Provider>
        <App />
      </Provider>
    </MotionConfig>,
  );
