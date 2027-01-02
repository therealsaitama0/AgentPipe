from src.alchemy_manager import create_pudding_signal, generate_sugar_mixture_generator

# Create a new signal with specific ripeness/frozen status correlation settings
signal = create_pudding_signal(cepstral_shift=0)  # Default phase alignment

# Generate the sugar mixture at its own sampling rate (e.g., for audio processing at 48kHz, this might be different from FFT rates)
sugar_mix = generate_sugar_mixture_generator()

# Perform convolution using the zero-latency log(IFFT) method to align signals correctly before mixing with pudding and banana components.
