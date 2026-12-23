import type { Education, SkillByCategory, Work } from "@frank/types";
import { get, type Readable, writable } from "svelte/store";

import { API_URL } from "./constants.ts";

type ResumeEndpoint = "educations" | "skills" | "works";

interface ResourceState<T> {
  data: T[];
  error?: string;
  status: "error" | "idle" | "loading" | "ready";
}

type Transport = (url: string) => Promise<Response>;

export interface ResumeData {
  educations: Readable<ResourceState<Education>>;
  load: (endpoint: ResumeEndpoint) => Promise<void>;
  skills: Readable<ResourceState<SkillByCategory>>;
  works: Readable<ResourceState<Work>>;
}

interface ResumeDataOptions {
  baseUrl?: string;
  transport?: Transport;
}

const createResource = <T>() =>
  writable<ResourceState<T>>({ data: [], status: "idle" });

const fetchResource = async <T>(
  store: ReturnType<typeof createResource<T>>,
  url: string,
  transport: Transport,
) => {
  const current = get(store);
  if (current.status === "loading" || current.status === "ready") {
    return;
  }

  store.set({ data: [], status: "loading" });

  try {
    const response = await transport(url);
    if (!response.ok) {
      throw new Error(`Request failed with status ${response.status}`);
    }
    const data = (await response.json()) as T[];
    store.set({ data, status: "ready" });
  } catch (err) {
    store.set({
      data: [],
      error: err instanceof Error ? err.message : String(err),
      status: "error",
    });
  }
};

export const createResumeData = (
  options: ResumeDataOptions = {},
): ResumeData => {
  const baseUrl = options.baseUrl ?? API_URL;
  const transport =
    options.transport ?? ((url: string) => globalThis.fetch(url));

  const educations = createResource<Education>();
  const skills = createResource<SkillByCategory>();
  const works = createResource<Work>();

  const load = async (endpoint: ResumeEndpoint) => {
    const url = new URL(endpoint, baseUrl).href;
    if (endpoint === "educations") {
      await fetchResource(educations, url, transport);
    } else if (endpoint === "skills") {
      await fetchResource(skills, url, transport);
    } else {
      await fetchResource(works, url, transport);
    }
  };

  return {
    educations,
    load,
    skills,
    works,
  };
};

export const resumeData = createResumeData();
