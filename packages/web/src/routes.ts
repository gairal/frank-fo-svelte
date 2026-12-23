export interface AppRoute {
  title: string;
  to: string;
}

export const ROUTES: readonly AppRoute[] = [
  { title: "Work", to: "/" },
  { title: "Education", to: "/education" },
  { title: "Skills", to: "/skills" },
];

const TRAILING_SLASH_RE = /\/+$/u;

export const normalizePath = (pathname: string): string =>
  pathname.replace(TRAILING_SLASH_RE, "") || "/";

export const titleForPath = (pathname: string): string => {
  const normalized = normalizePath(pathname);
  const match = ROUTES.find((route) => route.to === normalized);
  return match?.title ?? "";
};
