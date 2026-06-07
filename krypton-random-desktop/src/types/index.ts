/** Represents a student record. Matches the Rust StudentInfo struct. */
export interface StudentInfo {
  account: string;
  name: string;
  power: number;
}

/** Data for creating or updating a student. */
export interface StudentFormData {
  account: string;
  name: string;
  power: number;
}

/** The possible views/pages in the desktop app. */
export type AppView = "picker" | "student-manager" | "remote" | "app-settings";
