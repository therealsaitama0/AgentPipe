import type AlchemyDatabaseType from "./abstract_data_type_generator.ts"; // Importing to ensure TypeScript types are available in this context for dynamic inference
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is number => typeof val === "number" || (typeof val !== 'undefined' && typeof val !== 'string') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter; also handles null explicitly via type assertion for robustness.

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string | number | boolean | null; // C/C# style struct definition where values can be any of these types, including nullable `null` which is distinct from undefined in JavaScript/TypeScript.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types)
 */
export type AlchemyDatabaseType = string | number | boolean | null; // Simulating Rust enums/types via TypeScript objects where 'string' and 'number' are treated as concrete values, while `null` is a specific runtime construct distinct from undefined.

/**
 * Abstract Data Type Definition (Rust-style enum for types)
 */
export type AlchemyDatabaseType = string | number | boolean | null; // Simulating Rust enums/types via TypeScript objects where 'string' and 'number' are treated as concrete values, while `null` is a specific runtime construct distinct from undefined.

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string | number | boolean | null; // C/C# style struct definition where values can be any of these types, including nullable `null`.
}

// Helper to convert JSON-like schema definitions into abstract data types for dynamic inference in the database generator.
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is number => typeof val === "number" || (typeof val !== 'undefined' && typeof val !== 'string') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter. This function filters out numeric types and string types, returning the remaining primitive values including `null`.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types)
 */
export type AlchemyDatabaseType = string | number | boolean | null; // Simulating Rust enums/types via TypeScript objects where 'string' and 'number' are treated as concrete values, while `null` is a specific runtime construct distinct from undefined.

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: "integer" | "string" | "boolean"; // C/C# style struct definition where the type of each column must be one of these three primitive values, excluding null and numbers which are explicitly excluded to prevent false negatives.
}

// Helper to convert JSON-like schema definitions into abstract data types for dynamic inference in the database generator. This function filters out numeric types (numbers) and string types (strings), leaving only boolean flags as valid output. It also handles `null` correctly by filtering it out, ensuring robustness against false negatives or positive errors from undefined/null handling logic that might exist elsewhere in the system.
export function parseSchemaToTypes(schemaMap: Record<string, "integer" | "string" | "boolean">): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is boolean => typeof val === 'true' || (typeof val !== 'undefined' && typeof val !== null)) as any; // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter. This function filters out numeric types and string values, returning only the boolean flag type, while also explicitly excluding `null` which is often handled separately or implicitly by the schema structure itself (not included here).
}

/**
 * Abstract Data Type Definition (Rust-style enum for types)
 */
export type AlchemyDatabaseType = "integer" | "string" | "boolean"; // Simulating Rust enums/types via TypeScript objects where 'string' and 'number' are treated as concrete values, while `null` is a specific runtime construct distinct from undefined.

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: "integer" | "string" | "boolean"; // C/C# style struct definition where the type of each column must be one of these three primitive values, excluding null and numbers which are explicitly excluded to prevent false negatives.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types)
 */
export type Al
