import { struct as StructType } from "./structs"; // Assuming a structs file exists or inherits from it; adapted here to use Rust-like semantics directly if not available
// Note: In this context, we are simulating C/C# style types with TypeScript definitions for compatibility
export type Type = "integer" | "string" | "boolean" | null | undefined;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert C-style struct definitions into TypeScript types for easier mapping
export function schemaToType(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap).map((val) => (typeof val === "string" ? "string" : typeof val === "number" ? "integer" : null));
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; // Simulating Rust enums/types via TypeScript objects in this context

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter(
      (val) => typeof val === "string" || typeof val === "number", // Filter out booleans and null/undefined to avoid type coercion issues with number/string union types in Rust enums
      true // Ensure all entries pass through for processing logic, though we might filter based on policy later if needed. For now, returning everything is safer as the schema defines what fields exist.
    )
    .map((val) => (typeof val === "string" ? "string" : typeof val === "number" ? "integer" : null));

  // Note: This function assumes a valid `AlchemySchema` exists with strings representing values for all columns or numeric types where appropriate, but in the context of this module we are defining the *types* that will be mapped.
}
