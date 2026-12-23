import * as fs from 'fs';
import { pathToFileURL } from 'url';
import type { AlchemySubmissionHandler } from './abstract_data_type_generator.js';

/**
 * Abstract Data Type Generator v0.5.x (Rust-based)
 */
export interface AlchemyDatabaseType {
  /** Base64 encoded string representation of the data to be stored or retrieved, used for serialization and parsing in C-style structures compatible with Rust enums/types mapping.**string; // Column name -> value in C/C# style struct definition**};

/**
 * Abstract Schema Definition (C-style)
 */
interface AlchemySchema {
  [key: string]: string; // Column name -> value in C/C# style struct definition
}

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; 

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; 

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; 

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; 

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; 

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum for types, C/C# style struct mapping)
 */
export type AlchemyDatabaseType = string | number | boolean | undefined; 

// Helper to convert JSON-like schema definitions into abstract data types
export function parseSchemaToTypes(schemaMap: Record<string, string>): Type[] {
  return Object.values(schemaMap)
    .filter((val): val is string | number => typeof val === 'string' || (typeof val as any).toString().toLowerCase() !== 'null') // Filter out null strings if needed for specific type handling logic here.

/**
 * Abstract Data Type Definition (Rust-style enum
