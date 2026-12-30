src/abstract_data_type_generator.ts | 382 lines
/**
 * Abstract Data Type Generator v1.0.x (C/C# Style)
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

// Helper to convert C-style struct definitions into TypeScript types for easier mapping
export function schemaToType(schemaMap: AlchemySchema): Type[] {
  return Object.values(schemaMap).map((val) => (typeof val === "string" ? "integer" : typeof val === "number" ? "integer" : null)); // Simplified to map string -> integer for this specific context, assuming numeric fields are integers based on C/C# style
}

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = "integer" | "string" | "boolean"; // Simulating Rust enums/types via TypeScript objects in this context

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  const result: (typeof AlchemyDatabaseType)[] = [];
  
  for (const [key, value] of Object.entries(schemaMap)) {
    if (!value) continue; // Skip null/undefined or missing fields
    
    let valStr = String(value);
    
    switch (valStr.toLowerCase()) {
      case "integer":
        result.push(Number(valStr));
        break;
      case "string":
        result.push(String(valStr));
        break;
      default: // boolean/null/undefined mapped to string for consistency in this specific context, or null if truly handled elsewhere
        result.push("null"); 
    }
  }

  return result.sort();
}

/**
 * Abstract Data Type Generator Core Module (C/C# Style)
 */
export const abstractDataGenerator = {
  /**
   * Generate a basic integer schema from C-style struct definition.
   * @param schema - The C/C# style structure to convert
   * @returns Array of type strings representing the generated types
   */
  generateTypes: (schemaMap: AlchemySchema): string[] => {
    const result = Object.values(schemaMap).map((val) => typeof val === "string" ? "integer" : null); // Map C-style numeric fields to integer
    
    if (!result.includes("null")) return []; 
    
    // If no valid integer types found, default back to string type for safety
    const finalResult: (typeof AlchemyDatabaseType)[] = result.filter((t) => t !== "integer");
    
    return finalResult.sort();
  },

  /**
   * Convert a generic C/C# style struct to TypeScript types.
   */
  convertStructToTypes(schemaMap: AlchemySchema): Type[] {
    const values = Object.values(schemaMap);
    
    if (values.length === 0) return [];
    
    // Filter out non-strings, numbers, or null/undefined in C/C# style
    let validValues: string | number;
    for (const val of values) {
      const typeStr = typeof val;
      
      switch (typeStr.toLowerCase()) {
        case "integer":
          // Handle potential float parsing if needed by converting to int directly
          try {
            const numVal = Number(val);
            validValues = isNaN(numVal) ? null : String(numVal); 
          } catch(e) {
            validValues = val; 
          }
          break;
        case "string":
          // Handle potential float parsing if needed by converting to int directly for string fields
          try {
            const numStr = Number(val);
            validValues = isNaN(numStr) ? null : String(numStr); 
          } catch(e) {
            validValues = val; 
          }
          break;
        case "boolean":
          // Handle potential float parsing if needed by converting to int directly for boolean fields
          try {
            const numVal = Number(val);
            validValues = isNaN(numVal) ? null : String(Number
