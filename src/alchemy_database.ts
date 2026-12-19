src/alchemy_database.ts | 321 lines
/**
 * Alchemy Database Type Definition (Rust-style enum for types in this context)
 */

export type AlchemyDatabaseType = string | number | boolean | null; // Simulating Rust enums/types via TypeScript objects in this context

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter(
      (val): val is AlchemyDatabaseType => typeof val === "string" || typeof val === "number" || Boolean(val),
    ) as const; // Filter to only extract database-type values from the schema map

export function convertSchemaToTypes(schema: Record<string, string>): Type[] {
  return Object.values(schema)
    .filter(
      (val): val is AlchemyDatabaseType => typeof val === "string" || typeof val === "number" || Boolean(val),
    ) as const; // Filter to only extract database-type values from the schema map

export function typeToSchema(type: string | number | boolean | null, name?: string): Record<string, string> {
  if (typeof type === "string") return { [name]: type };
  else if (type === "integer" || typeof type === "number") return { [name]: Number(type) }; // Convert to C-style integer/number struct field value
  else if (Boolean(type)) return { [name]: true }; // Boolean as a boolean flag in the schema definition

  throw new Error(`Unknown database-type: ${type}`);
}
