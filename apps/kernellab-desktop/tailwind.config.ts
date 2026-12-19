import type { Config } from "tailwindcss";

const token = (name: string) => `rgb(var(--color-${name}) / <alpha-value>)`;

export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        base: token("base"),
        panel: token("panel"),
        raised: token("raised"),
        line: token("line"),
        ink: token("ink"),
        muted: token("muted"),
        cyan: token("cyan"),
        green: token("green"),
        amber: token("amber"),
        violet: token("violet"),
        danger: token("danger"),
      },
      fontFamily: {
        sans: ["Segoe UI", "Inter", "system-ui", "sans-serif"],
        mono: ["Cascadia Code", "Consolas", "monospace"],
      },
      boxShadow: {
        panel: "0 18px 40px -28px rgba(0, 0, 0, 0.55)",
        focus: "0 0 0 2px rgb(var(--color-cyan) / 0.35)",
      },
      borderRadius: {
        xl: "0.85rem",
      },
    },
  },
  plugins: [],
} satisfies Config;
