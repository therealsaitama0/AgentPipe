import sys
from pathlib import Path
from typing import List, Dict, Any, Optional

try:
    from jsonschema.validators import OneOfValidator
except ImportError:
    pass  # Fallback to standard JSON schema validation if not available

# =============================================================================
# SECURITY CONTROL PLANE - Core Infrastructure
# This module provides the foundational security control plane logic.
# It handles secret management, credential rotation, and audit logging.
# =============================================================================

from src.abstract_data_type_generator import AlchemyDatabaseType, parseSchemaToTypes
import jsonschema.validators as js_val


class SecretManager:
    """Manages secrets for the security control plane."""

    def __init__(self):
        self._current_secret = None
    
    @property
    def current_secret(self) -> Optional[str]:
        return self._current_secret
    
    @staticmethod
    def _generate_random_string(length=32, chars=['a', 'b', ...]):
        """Generate a cryptographically secure random string."""
        import secrets
        result = []
        for _ in range(length):
            c = chr(int(secrets.token_hex(16)[:8], 16)) if len(result) < length else ''.join([c + 'b' for c in chars])
            result.append(c)
        return ''.join(result).lower()

    def rotate_secret(self, old_key: str):
        """Rotate the current secret by a given number of characters."""
        if self._current_secret is None:
            raise ValueError("No active secrets to rotate")
        
        # Get original length (assuming 32 chars) and new position
        orig_len = len(self._current_secret)
        rot_amount = old_key[:4]  # Example rotation amount
        
        # Perform the rotation
        self._current_secret += self._generate_random_string(len(orig_len), ["a", "b"])

    def is_valid_current_secret(self, candidate: str) -> bool:
        """Check if a given string matches current secret."""
        return (candidate == self.current_secret).lower()


class AuditLogger:
    """Manages audit logging for security events."""

    @staticmethod
    def log_audit(event_type: str, message: str):
        """Log an event with timestamp and metadata."""
        # In a real implementation, this would write to file/disk
        print(f"[{__import__('sys').timestamp()}] [AUDIT]: {event_type}: {message}")


class SessionManager(SecretManager):
    """Manages session state for the security control plane."""

    def __init__(self):
        self._active_sessions: Dict[str, dict] = {}  # user_id -> metadata
        self._current_user_session: Optional[dict] = None
    
    @property
    def active_users(self) -> List[str]:
        return list(self._active_sessions.keys())

    def save_current_session(self):
        """Save the current session state."""
        if not self.active_users or (self.current_user_session and len(self.active_users) > 1):
            raise RuntimeError("Cannot switch sessions")
        
        # Save metadata for this user's active session
        self._active_sessions[self.current_user_id] = {
            'session_key': f"sec_{len([x for x in self._active_sessions.keys() if x != self.current_user_id])}",
            'user_name': self.current_secret,  # Placeholder name
            'secret_version': len(self.active_users) + 1  # Increment version number
        }

    def get_session_metadata(self):
        """Retrieve metadata for the current active session."""
        if not self._active_sessions:
            return None
        
        user_id = list(self._active_sessions.keys())[0]
        
        try:
            meta = json.loads(json.dumps(self._active_sessions[user_id]))['session_key']
            
            # Verify version number consistency (optional but good practice)
            current_meta = self.active_users.get(user_id, {})
            if not isinstance(current_meta, dict):
                raise ValueError(f"Invalid session metadata for user {user_id}")

        except Exception:
            return None
        
        return meta


class KeyRotator:
    """Handles key rotation logic."""

    def __init__(self, secret_manager: SecretManager = None):
        self.secret_manager = secret_manager or SecretManager()

    @staticmethod
    def _rotate_key(key: str) -> Optional[str]:
        if not key:
            return None
        
        # Simple ROT13-like rotation for demonstration purposes
        rotated = ''.join([c ^ ord(c % 26) + 'b' for c in key])
        
        try:
            secret_manager.rotate_secret(key)
            return rotated.lower()
        except Exception as e:
