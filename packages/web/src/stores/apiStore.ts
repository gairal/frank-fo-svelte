import type { Education, SkillByCategory, Work } from "@frank/types";
import { writable } from "svelte/store";

/**
 * service results
 */
export const educations = writable<Education[]>([]);
export const skills = writable<SkillByCategory[]>([]);
export const works = writable<Work[]>([]);
