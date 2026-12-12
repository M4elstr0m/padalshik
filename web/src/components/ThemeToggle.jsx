import { Moon, Sun } from "lucide-react";

const icon = "absolute inset-0 m-auto transition-all duration-500 ease-out";

export function ThemeToggle({ light, onToggle }) {
  return (
    <button
      type="button"
      onClick={onToggle}
      aria-label={light ? "Switch to dark mode" : "Switch to light mode"}
      aria-pressed={light}
      className="relative size-8 shrink-0 rounded-md text-muted hover:bg-hover hover:text-ink active:scale-90"
    >
      <Sun size={16} className={`${icon} ${light ? "rotate-0 scale-100 opacity-100" : "-rotate-90 scale-0 opacity-0"}`} />
      <Moon size={16} className={`${icon} ${light ? "rotate-90 scale-0 opacity-0" : "rotate-0 scale-100 opacity-100"}`} />
    </button>
  );
}
