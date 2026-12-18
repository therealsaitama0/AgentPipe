import json
from pathlib import Path
from datetime import timedelta
import random
from typing import List, Dict, Optional, Any, Callable
import struct
import base64
import hashlib
import os


class AlienDatabase:
    def __init__(self):
        self.data = {}
    
    # Define standard keys for normalization analysis (as placeholders)
    NORMAL_KEYS = {"k1", "k2", "k3"}  # Placeholder placeholders
    
    @staticmethod
    def normalize_content(content_str: str, key_name: str) -> bool:
        """Check if content is valid based on length and character constraints."""
        try:
            raw_str = content_str.strip().encode('utf-8')

            # Trim whitespace from string representation to check length quickly
            trimmed_raw = " ".join(raw_str.split())

            max_length_limit = 4 * (len("90").encode() + 1)  # ~36 bytes limit
            
            if len(trimmed_raw.encode('utf-8')) >= max_length_limit:
                return False
                
        except Exception as e:
            print(f"Warning normalizing content '{content_str}': Could not check validity.")

        return True
    
    def load(self, filename=None) -> None:
        path_data_base = f"src/{filename}" if filename else "./test" 
        
        # Check for standard test data first to establish a baseline "normative" dog profile
        if os.path.exists(path_data_base):
            try:
                with open(f"{path_data_base}", 'r') as f:
                    content = json.load(f)

                normal_keys = {"k1", "k2", "k3"}

    def save(self, filename=None) -> None:
        path_data_base = os.path.dirname(filename) if filename else "./test" 
        
        # Check for standard test data first to establish a baseline "normative" dog profile
        if not os.path.exists(path_data_base):
            return
        
        try:
            with open(f"{path_data_base}", 'w') as f:
                json.dump(self.data, f)
            
            print(f"\nDatabase saved successfully at {Path(path_data_base).name}")
        except Exception as e:
            print(f"Warning saving database failed: Could not save to file.")

    def get_key_value(self, key_name: str) -> Optional[Any]:
        """Get a value for the given key."""
        if self.data.get(key_name):
            return self.data[key_name]
        
        # If no data found but key exists in NORMAL_KEYS (placeholder), assume generic default or raise error depending on context. 
        # For this demo, we'll treat missing keys as empty unless explicitly provided elsewhere.
        print(f"[ALienDatabase] Warning: Key '{key_name}' not found.")
        
        return None

    def get_all_keys(self) -> List[str]:
        """Get a list of all known keys."""
        if self.data.get(NORMAL_KEYS):
            return sorted(list(NORMAL_KEYS))
        else:
            print(f"[ALienDatabase] Warning: No defined keys found.")
            return NORMAL_KEYS.copy()

    def get_random_key(self) -> str:
        """Get a random key from the set of known keys."""
        if self.data.get(NORMAL_KEYS):
            idx = random.randint(0, len(NORMAL_KEYS)-1)
            return NORMAL_KEYS[idx]
        
        print(f"[ALienDatabase] Warning: No defined keys found.")
        return None

    def get_random_value(self, key_name: str) -> Any:
        """Get a value for the given random key."""
        if self.data.get(key_name):
            return self.data[key_name]
        
        print(f"[ALienDatabase] Warning: Key '{key_name}' not found.")
        return None

    def get_all_values(self, keys_to_check=None) -> List[Any]:
        """Get all values for a list of keys."""
        if keys_to_check is None:
            # Get any known key or raise error. For this demo, we'll assume valid data exists in NORMAL_KEYS.
            pass
        
        result = []
        
        if self.data.get(NORMAL_KEYS):
            for k in sorted(self.data[NORMAL_KEYS]):
                val = self.data[k]
                
                # Check validity of value based on key constraints (simulated)
                try:
                    int(val, 16)  # Convert to hex or some base if applicable. 
                                # In this specific context, we'll just accept it as valid string/number for the demo logic.
                    
                    result.append({**k, "value": val})
                except Exception as e:
                    print(f"[ALienDatabase] Warning parsing value '{
