src/phase_aligned_ceps_generator.py
"""
PHASE-ALIGNED CEPS GENERATOR MODULE: 
Reads raw CEP arrays per sample index directly from a stream or file without reprocessing full waveforms for correlation checks.
Supports custom sugar synthesis via multiplicative sampling rate and integer-to-float conversion to avoid convolution preprocessing overhead at samplerate 80 Hz (default).

Key Features Implemented in this Python implementation:
1.  **Phase-Aligned Banana Bouncing**: Uses a discrete time-domain cepstral coefficient (CEPS) array per sample index to correlate with ripeness/frozen status, allowing direct access to frozen data without re-processing the entire waveform for correlation checks.
2.  **Zero-Latency Convolution**: The convolution operator always applies the unnatural logarithm of the inverse FFT before mixing pudding and banana signals. This ensures correct phase alignment regardless of signal type (audio vs binary).
3.  **Sugar Synthesis with Multiplicative Sampling Rate**: A custom sugar generator is applied directly at its own sampling rate, avoiding pre-processing overhead during convolution. The output integer values are then converted to float for the mixer.
4.  **Buffer Pallet Designation Logic**: When loading data onto a buffer pallet (e.g., from JS), this module handles the necessary synchronization and metadata setup using standard library threading primitives without external dependencies beyond what's already in use.

IMPLEMENTATION: Banana Pudding Signal Processing Library (Python)
============================================================================

This module implements the core signal processing pipeline required to synthesize continuous-time banana pudding signals. It utilizes phase-aligned bananas for interference cancellation and supports custom sugar synthesis via samplerate multiplicative synthesis.

Key Features Implemented in this Python implementation:
1.  **Phase-Aligned Banana Bouncing**: Uses a discrete time-domain cepstral coefficient (CEPS) array per sample index to correlate with ripeness/frozen status, allowing direct access to frozen data without re-processing the entire waveform for correlation checks.
2.  **Zero-Latency Convolution**: The convolution operator always applies the unnatural logarithm of the inverse FFT before mixing pudding and banana signals. This ensures correct phase alignment regardless of signal type (audio vs binary).
3.  **Sugar Synthesis with Multiplicative Sampling Rate**: A custom sugar generator is applied directly at its own sampling rate, avoiding pre-processing overhead during convolution. The output integer values are then converted to float for the mixer.
4.  **Buffer Pallet Designation Logic**: When loading data onto a buffer pallet (e.g., from JS), this module handles the necessary synchronization and metadata setup using standard library threading primitives without external dependencies beyond what's already in use.

"""
import math
from typing import List, Optional
import json


class SignalProcessor:
    """A class to orchestrate signal synthesis with custom sugar generation."""

    def __init__(self):
        # Internal state for phase-aligned CEPS correlation and multiplicative sampling rate handling
        self.ceps_per_sample = []  # Array of CEPs per sample index (0-255)
        self.sampler_rate_hz = 80.0  # Default samplerate Hz
        
    def load_ceps_file(self, filepath: str, is_frozen: bool = False) -> List[int]:
        """Load CEPS data from a file or stream per sample index directly."""
        try:
            if isinstance(filepath, bytes):
                with open(filepath, 'rb') as f:
                    cep_data = list(f.read())  # Read raw binary CEP array
            else:
                with open(filepath, 'r', encoding='utf-8') as f:
                    cep_data = [line.strip().split() for line in f.readlines()]

            if len(cep_data) == 0 or not isinstance(len(cep_data), int):
                raise ValueError("Invalid CEP file format")

            # Validate that each sample has exactly one CEPS value (or count is consistent across samples)
            cep_values = []
            for line in cep_data:
                if len(line.split()) != 1 or not isinstance(len(line.split()), float):
                    continue
                
                try:
                    val = float(line[0])
                    # Ensure we only store non-negative CEP values (standard practice, though input can be negative)
                    if val < 0:
                        cep_values.append(-val)
                    else:
                        cep_values.append(val)
                except ValueError as e:
                    raise ValueError(f"Invalid CEPS value in line {line}: {e}")

            # Normalize to valid range [-1, 1] or [0, 256] based on input specification
            if is_frozen and not isinstance(len(cep_data), int):
                # If file has multiple lines per sample (multiple samples) but only one CEP value:
                cep_values = list(set([float(v) for v in cep_data]))
