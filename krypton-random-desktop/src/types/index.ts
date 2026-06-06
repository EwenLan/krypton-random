/** Represents a student record. Matches the Rust StudentInfo struct. */
export interface StudentInfo {
  account: string;
  name: string;
  password_hash: string;
  power: number;
}

/** Data required to create or update a student (password is handled separately). */
export interface StudentFormData {
  account: string;
  name: string;
  password?: string;
  power: number;
}

/** The possible views/pages in the desktop app. */
export type AppView = "picker" | "student-manager" | "settings" | "exam";
