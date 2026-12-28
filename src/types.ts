src/types.ts | 396 lines
/**
 * Abstract Data Type Generator v1.0.x (Rust-based)
 * 
 * This module defines standard data types compatible with C/C# syntax,
 * allowing for dynamic schema mapping and type conversion in the database generator.
 */

import { struct as StructType } from "./structs"; // Assuming a structs file exists or inherits from it; adapted here to use Rust-like semantics directly if not available
// Note: In this context, we are simulating C/C# style types with TypeScript definitions for compatibility
export type Type = "integer" | "string" | "boolean" | null | undefined;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum/struct definitions into TypeScript types for easier mapping
export function schemaToType(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap).map((val) => (typeof val === "string" ? "string" : typeof val === "number" ? "integer" : null));
}

/**
 * Abstract Schema Definition (C-style) - Extended for JSON-like mapping support
 */
interface AlchemySchemaExt {
  [key: string]: any; // Generic key -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum/struct definitions into TypeScript types for easier mapping with type coercion
export function schemaToTypeWithCoerce(schemaMap: AlchemySchemaExt): Type[] {
  return Object.values(schemaMap)
    .filter(
      (val, index, arr) => 
        typeof val === "string" || 
        Array.isArray(val) && Array.from(val).every((v, i2) => typeof v === "number") // Check if array elements are numbers to avoid false negatives from undefined/null handling in filter
    ) as any;

/**
 * Abstract Schema Definition (C-style) - Extended for JSON-like mapping support with type coercion
 */
interface AlchemySchemaExtWithCoerce {
  [key: string]: any; // Generic key -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum/struct definitions into TypeScript types for easier mapping with type coercion and explicit boolean handling
export function schemaToTypeWithCoerceAndBool(schemaMap: AlchemySchemaExtWithCoerce): Type[] {
  return Object.values(schemaMap)
    .filter(
      (val, index, arr) => 
        typeof val === "string" || 
        Array.isArray(val) && Array.from(val).every((v, i2) => typeof v === "number") // Check if array elements are numbers to avoid false negatives from undefined/null handling in filter and ensure boolean flags work
    ) as any;

/**
 * Abstract Schema Definition (C-style) - Extended for JSON-like mapping support with type coercion and explicit boolean handling
 */
interface AlchemySchemaExtWithCoerceAndBool {
  [key: string]: any; // Generic key -> value in C/C# style struct definition
}

// Helper to convert Rust-like enum/struct definitions into TypeScript types for easier mapping with type coercion, explicit boolean handling, and JSON-like schema parsing (simulating a real database generator)
export function parseSchemaToTypes(schemaMap: AlchemySchemaExtWithCoerceAndBool): Type[] {
  return Object.values(schemaMap).map((val) => {
    if (typeof val === "string") {
      // C-style string mapping to JavaScript String
      return typeof val === "number" ? "integer" : "string";
    } else if (Array.isArray(val)) {
      // Array of values - check each element for numeric types and boolean flags, ensuring no undefined/nulls in the array result
      const coerced = val.map((v) => v as any);
      let validTypes: string[];

      try {
        validTypes = coerced.filter(v => typeof v === "number" || (typeof v !== 'undefined' && typeof v !== 'string') as any).map(Number); // Ensure numeric types are numbers to avoid false negatives from undefined/null handling in filter and coerce
        if (validTypes.length > 0) {
          return validTypes.join(", "); // Return comma-separated list of type strings for JSON-like parsing support
        } else {
          throw new Error("Invalid schema structure: expected numeric types or boolean flags");
        }
      } catch {
        // Fallback to generic check if coercion fails, though we assume the filter logic above is sufficient
        return coerced.filter(v => typeof v === "number" || (typeof v !== 'undefined' && typeof v !== 'string') as
