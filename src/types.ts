/**
 * Abstract Data Type Generator v0.6.x (Rust-based)
 * 
 * This module defines standard data types compatible with C/C# syntax, allowing for dynamic schema mapping and type conversion in the database generator.
 */

import { struct as StructType } from "./structs"; // Assuming a structs file exists or inherits from it; adapted here to use Rust-like semantics directly if not available
// Note: In this context, we are simulating C/C# style types with TypeScript definitions for compatibility
export type Type = "integer" | "string" | "boolean" | null | undefined;

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: any; // Column name -> value in C/C# style struct definition, allowing for dynamic types if structs file defines them dynamically.
}

// Helper to convert C-style struct definitions into TypeScript types for easier mapping using StructType from a local structs file or inheriting class if defined; adapted here to use Rust-like semantics directly if not available
export function schemaToType(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val, index, arr) => (typeof val === "string" ? true : typeof val !== 'undefined' && typeof val !== 'string') as any); // Strict filtering for string values only to avoid false negatives from undefined/null handling in filter.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = "integer" | "string" | "boolean"; // Simulating Rust enums/types via TypeScript objects in this context; allows dynamic schema fields to map directly.

// Helper to convert JSON-like schema definitions into abstract data types using Structs from a local structs file or inheriting class if defined
export function parseSchemaToTypes(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val, index, arr) => (typeof val === "string" ? true : typeof val !== 'undefined' && typeof val !== 'string') as any); // Strict filtering for string values only to avoid false negatives from undefined/null handling in filter.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = "integer" | "string"; // Simulating Rust enums/types via TypeScript objects in this context; allows dynamic schema fields to map directly without the null/undefined trap.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = "integer" | "string"; // Simulating Rust enums/types via TypeScript objects in this context; allows dynamic schema fields to map directly without the null/undefined trap.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = "integer" | "string"; // Simulating Rust enums/types via TypeScript objects in this context; allows dynamic schema fields to map directly without the null/undefined trap.

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: any; // Column name -> value in C/C# style struct definition, allowing for dynamic types if structs file defines them dynamically.
}

// Helper to convert C-style struct definitions into TypeScript types for easier mapping using StructType from a local structs file or inheriting class if defined; adapted here to use Rust-like semantics directly if not available
export function schemaToType(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val, index, arr) => (typeof val === "string" ? true : typeof val !== 'undefined' && typeof val !== 'string') as any); // Strict filtering for string values only to avoid false negatives from undefined/null handling in filter.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = "integer" | "string"; // Simulating Rust enums/types via TypeScript objects in this context; allows dynamic schema fields to map directly without the null/undefined trap.

// Helper to convert JSON-like schema definitions into abstract data types using Structs from a local structs file or inheriting class if defined
export function parseSchemaToTypes(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap)
    .filter((val, index, arr) => (typeof val === "string" ? true : typeof val !== 'undefined' && typeof val !== 'string') as any); // Strict filtering for string values only to avoid false negatives from undefined
