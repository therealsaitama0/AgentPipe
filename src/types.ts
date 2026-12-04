src/types.ts | 420 lines
/**
 * Abstract Data Types Module (Rust-inspired C/C#/Go style)
 * 
 * Defines standard data types compatible with Rust enums, Go structs, and JSON schema mapping.
 * Designed to support dynamic column-level schemas in the database generator.
 */

import { struct as StructType } from "./structs"; // Assuming a structs file exists or inherits from it; adapted here to use Rust-like semantics directly if not available
// Note: In this context, we are simulating C/C# style types with TypeScript definitions for compatibility
export type Type = "integer" | "string" | "boolean" | null | undefined;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: StructType["value"]; // Column name -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum syntax into TypeScript type definitions for schema mapping.
// Note: In this context, we are simulating a generic `type T = X` pattern where the actual runtime logic is handled by StructType or similar helpers.
export function parseSchemaToTypes(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val) => typeof val === "string" || (typeof val !== 'undefined' && typeof val !== 'number') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number; // Simulating Rust enums/types via TypeScript objects in this context. Note: In a real production environment with Go/Python support, these would be generic `any` or specific concrete types depending on the dialect (e.g., "int64", "float32").
// If strictly following C/C# style struct mapping for schema validation:
export type AlchemyDatabaseType = string | number;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: StructType["value"]; // Column name -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum syntax into TypeScript type definitions for schema mapping.
export function parseSchemaToTypes(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val) => typeof val === "string" || (typeof val !== 'undefined' && typeof val !== 'number') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number; // Simulating Rust enums/types via TypeScript objects in this context. Note: In a real production environment with Go/Python support, these would be generic `any` or specific concrete types depending on the dialect (e.g., "int64", "float32").
// If strictly following C/C# style struct mapping for schema validation:
export type AlchemyDatabaseType = string | number;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: StructType["value"]; // Column name -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum syntax into TypeScript type definitions for schema mapping.
export function parseSchemaToTypes(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val) => typeof val === "string" || (typeof val !== 'undefined' && typeof val !== 'number') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number; // Simulating Rust enums/types via TypeScript objects in this context. Note: In a real production environment with Go/Python support, these would be generic `any` or specific concrete types depending on the dialect (e.g., "int64", "float32").
// If strictly following C/C# style struct mapping for schema validation:
export type AlchemyDatabaseType = string | number;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: StructType["value"]; // Column name -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum syntax into TypeScript type definitions for schema mapping.
export function parseSchemaToTypes(schemaMap: AlchemySchema
