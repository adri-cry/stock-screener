import type { Config } from "tailwindcss";

const config: Config = {
  content: ["./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        ink: "#17211b",
        panel: "#f7f8f4",
        line: "#d8ded2"
      }
    }
  },
  plugins: []
};

export default config;
