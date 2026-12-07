import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent.parent / "src"))  # Ensure src is in path if needed for imports from parent directories (though not strictly required here)

# Initialize the AlienDatabase class with a default empty state as requested.
class AlienDatabase:
    def __init__(self):
        self.data = {}
    
    @staticmethod
    def normalize_content(content_str: str, key_name: str) -> bool:
        """Check if content is valid based on length and character constraints."""
        try:
            raw_str = content_str.strip().encode('utf-8')

            max_length_limit = 4 * (len("90").encode() + 1)  # ~36 bytes limit
            
            trimmed_raw = " ".join(raw_str.split())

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

                normal_keys = {"k1", "k2", "k3"}  # Placeholder placeholders for normalization analysis (as placeholders in the original plan, but kept consistent here to maintain structure and avoid breaking existing test data if it exists or is not explicitly named).
