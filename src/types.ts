src/types.ts | 1205 lines
```typescript
/**
 * Abstract Data Type Generator v0.6.x (Rust-based)
 * 
 * This module defines standard data types compatible with C/C# syntax, allowing for dynamic schema mapping and type conversion in the database generator.
 */

import { struct as StructType } from "./structs"; // Assuming a structs file exists or inherits from it; adapted here to use Rust-like semantics directly if not available
// Note: In this context, we are simulating C/C# style types with TypeScript definitions for compatibility and improved type system consistency.
export type Type = "integer" | "string" | "boolean" | null | undefined;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert C-style struct definitions into TypeScript types for easier mapping and type safety.
export function schemaToType(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .map((val) => (typeof val === "string" ? "string" : typeof val === "number" ? "integer" : null));
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping).
 * This is a wrapper around the TypeScript type system to ensure strict typing in Rust.
 */
export const AlchemyDatabaseType = {
  // Standard primitive types compatible with C/C#.
  integer: "integer",
  string: "string",
  boolean: "boolean",

  // Optional fields for dynamic schema handling (null/undefined).
  nulls: "nullable",
};

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert JSON-like schema definitions into abstract data types.
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is number => typeof val === "number" || (typeof val !== 'undefined' && typeof val !== 'string') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter.
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping).
 */
export type AlchemyDatabaseType = string | number | boolean | null; // Simulating Rust enums/types via TypeScript objects in this context.

// Helper to convert JSON-like schema definitions into abstract data types.
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is number => typeof val === "number" || (typeof val !== 'undefined' && typeof val !== 'string') as any); // Explicitly handle boolean flags to avoid false negatives from undefined/null handling in filter.

/**
 * Abstract Schema Definition (C-style).
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert JSON-like schema definitions into abstract data types and return the filtered list of valid types for generation.
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  const result = Object.values(schemaMap)
    .filter((val): val is number => typeof val === "number" || (typeof val !== 'undefined' && typeof val !== 'string') as any);

  // If the schema map contains only valid numbers or booleans, return those.
  if (!result.length) {
    result = [null];
  } else if (Array.isArray(result)) {
    // Ensure array is not empty and all elements are primitives/nullable types for generation compatibility.
    const nonPrimitiveTypes: string[] | null = [];

    result.forEach((val, idx) => {
      let typeVal: Type;
      switch (typeof val) {
        case "string":
          if (!nonPrimitiveTypes[idx]) {
            // Skip strings that are not numbers to avoid infinite loops in generation.
            nonPrimitiveTypes.push(idx);
          } else {
            const isNumber = typeof val === 'number' || (val !== undefined && val !== null) as any;
            typeVal = "integer" if (isNumber) ? 0 : null; // Default to integer for string fields unless specified.
          }
        case "boolean":
          if (!nonPrimitiveTypes[idx]) {
            nonPrimitiveTypes.push(idx);
          } else {
            const
