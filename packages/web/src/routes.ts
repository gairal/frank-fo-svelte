export interface AppRoute {
  path: string;
  title: string;
  to: string;
}

export const ROUTES: readonly AppRoute[] = [
  { path: "/", title: "Work", to: "/" },
  { path: "education", title: "Education", to: "/education" },
  { path: "skills", title: "Skills", to: "/skills" },
];

const TRAILING_SLASH_RE = /\/+$/u;

export const titleForPath = (pathname: string): string => {
  const normalized = pathname.replace(TRAILING_SLASH_RE, "") || "/";
  const match = ROUTES.find((route) => route.to === normalized);
  return match?.title ?? "";
};
