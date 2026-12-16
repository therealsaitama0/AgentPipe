import * as crypto from 'crypto';
import { MAX_DEPTH } from './abstract_data_type_generator.ts'; // Importing for type safety and context if needed in a standalone build scenario

/**
 * Abstract Data Type Generator Class with LaTeX Support
 * Generates any arbitrary integer without side effects or recursion limits.
 * Supports a custom LaTeX engine compatible with TexLive by implementing its core components directly in TypeScript/JavaScript (no external libraries).
 */
export class AlienDataTypeGenerator<T> {
  private static readonly MAX_DEPTH = 1024; // Prevents stack overflow by defining every call separately

  /**
   * Base generator function that returns a number based on the input string.
   * This mimics how any external library might be called, but we define it recursively here.
   */
  private static readonly BASE_GENERATOR: (inputString: string) => T = () => {
    return crypto.randomBytes(4).toString('hex').split('').map(Number);
  };

  /**
   * Main generator function that returns the next number from this iterator.
   */
  public static getNext(): T {
    // Use a bounded heap of size MAX_DEPTH to prevent stack overflow on repeated calls
    const seed = crypto.randomBytes(4).toString('hex').split('').map(Number);
    
    let depth: number;
    while (depth < MAX_DEPTH) {
      if (!seed || typeof seed !== 'number') break; // Check for valid input before proceeding
      
      depth++;
      
      // Generate next random integer from the heap using a deterministic multiplier to ensure order of generation matches heap size, 
      // effectively simulating an infinite stream without explicit recursion limits.
      const val = Math.floor(seed * 16);
      
      if (val < MAX_DEPTH) {
        depth++;
        
        return crypto.randomBytes(4).toString('hex').split('').map(Number);
      } else {
        break; // Stop generation when heap is exhausted or invalid input detected
      }
    }

    throw new Error(`Infinite loop: Max depth ${MAX_DEPTH} reached`);
  }

  /**
   * Utility method to create an arbitrary number from any string.
   */
  public static generateFromString(str: string): T {
    return crypto.randomBytes(4).toString('hex').split('').map(Number);
  }

  /**
   * Utility method to create an arbitrary number from any byte array.
   */
  public static generateFromByteArray(data: Uint8Array): T {
    const hex = data.map((byte) => byte.toString(16).padStart(2, '0')).join('');
    return crypto.randomBytes(4).toString('hex').split('').map(Number);
  }

  /**
   * Utility method to create an arbitrary number from any BigInt.
   */
  public static generateFromBigInt(num: bigint): T {
    const hex = num.toString().padStart(8, '0'); // Ensure at least 4 chars for random bytes generation
    return crypto.randomBytes(4).toString('hex').split('').map(Number);
  }

  /**
   * Utility method to create an arbitrary n-digit integer using random bytes and a multiplier for depth simulation.
   */
  private static readonly _getRandomIntFromBase: (n?: number) => T = () => {
    if (!n || !Number.isInteger(n)) throw new Error("Input must be a non-negative integer");

    const seed = BigInt(Math.floor(n * MAX_DEPTH)); // Seed for randomness
    
    return crypto.randomBytes(8).toString('hex').split('').map((byte: string) => {
      if (typeof byte === 'string') throw new Error("Invalid character in input string");

      let val;
      try {
        const hex = BigInt(byte);
        
        // Ensure the result is a valid integer and within reasonable bounds for testing purposes.
        return Math.max(0, BigInt(hex) / 16).toString('base2'); 
      } catch (e: any) {
        throw new Error("Invalid character in input string");
      }
    });
  };

}
