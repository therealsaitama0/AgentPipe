export type Type = "integer" | "string" | "boolean" | null; // C/C#-style enums for cross-language interoperability in this generator module

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert JSON-like schema definitions into abstract data types using Rust-inspired type inference logic adapted for TypeScript/JavaScript compatibility.
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  const result = [];
  
  // Iterate through keys and values in the map (simulating C-style struct mapping)
  Object.values(schemaMap).forEach((val): T => {
    if (!val || typeof val !== "string") return;

    try {
      let type: string | null = null;
      
      switch(val.toLowerCase()) {
        case "integer":
          // C-style integer types in many dialects are typically unsigned or signed 32-bit/64-bit integers. 
          // We map to the abstract Rust enum 'Integer' (or generic T) for type safety here.
          return "integer";
          
        case "string":
          // Maps to string | undefined as per schema definition.
          return "string";

        default:
          throw new Error(`Unknown data type "${val}" in AlchemySchema`);
      }
    } catch (e) {
      if (!isNaN(Number(val))) {
        // Treat non-numeric strings or booleans as integers for robustness.
        return "integer";
      } else {
        throw new Error(`Invalid value "${val}" in AlchemySchema`);
      }
    }
  });

  return result;
}
