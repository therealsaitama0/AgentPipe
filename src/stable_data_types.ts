src/abstract_schema_to_type.js
/**
 * Helper to convert C/C#-style schema keys (column names) into strings/tuples from an existing struct file and return TypeScript types for the database generator.
 */
export function parseSchemaToTypes(schemaMap: AlchemySchema): Type[] {
  const typeNames = Object.keys(schemaMap);

  // Map column name to a string representation of its value type
  // This is a simplified mapping based on common patterns in C/C++/JSON-style structs.
  return typeNames.map((columnName) => {
    let typeName: 'string' | 'integer' | 'boolean' = columnName;

    switch (typeName.toLowerCase()) {
      case 'int':
        // Assume integer types are either signed or unsigned based on context
        if (schemaMap[columnName] === 0n || schemaMap[columnName] !== undefined) typeName = "integer";
        else throw new Error(`Unknown column name: ${columnName}`);

      case 'str':
        return "string";

      default:
        // Fallback for unknown types or malformed keys, returning null as a placeholder type in this context.
        return null;
    }
  });
}
