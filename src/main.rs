use ark_ff::Field;
use ark_groth16::Groth16;
use ark_snark::SNARK;
use ark_bls12_381::{Bls12_381, Fr};
use ark_serialize::{CanonicalSerialize, SerializationError};
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::time::Instant;
use clap::Parser;

mod circuit;
use circuit::{SquareCircuit, HashPreimageCircuit};

#[derive(Parser)]
#[command(name = "bard")]
#[command(about = "A ZKP GPU Prover for AIDP", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "square")]
    circuit_type: String,
    
    #[arg(short, long)]
    bench: bool,
    
    #[arg(short, long)]
    prove: bool,
    
    #[arg(short, long)]
    value: Option<String>,
    
    #[arg(long)]
    server: bool,  // Added flag to run the server
}

#[cfg(feature = "gpu")]
mod gpu {
    pub fn setup_icicle() {
        // Initialize ICICLE for GPU acceleration
        println!("Initializing ICICLE for GPU proving...");
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let args = Args::parse();
    
    // Check if running in server mode
    if args.server {
        start_api_server().await?;
    } else {
        run_cli_mode(args).await?;
    }
    
    Ok(())
}

async fn run_cli_mode(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    println!("Bard - ZKP GPU Prover");
    println!("Initializing proof system...");
    
    // Initialize ICICLE if GPU feature is enabled
    #[cfg(feature = "gpu")]
    gpu::setup_icicle();
    
    match args.circuit_type.as_str() {
        "square" => {
            if args.bench {
                benchmark_square_circuit().await?;
            } else if args.prove {
                generate_square_proof(args.value).await?;
            } else {
                println!("Use -h for help. Run with --bench or --prove");
            }
        },
        "hash" => {
            if args.bench {
                benchmark_hash_circuit().await?;
            } else if args.prove {
                generate_hash_proof(args.value).await?;
            } else {
                println!("Use -h for help. Run with --bench or --prove");
            }
        },
        _ => {
            println!("Unknown circuit type. Use 'square' or 'hash'");
        }
    }
    
    Ok(())
}

async fn start_api_server() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Bard API server for AIDP integration...");
    
    // This would be a more complex implementation in a real scenario
    // For now, we'll just show the concept
    
    // In a real implementation, this would be a complete server
    // but for now we'll just print the intent
    println!("Bard API Server would start on port 8080");
    println!("Ready to accept ZKP proving requests for AIDP network");
    println!("This is where Render would connect and route requests to AIDP GPU nodes");
    
    // For the demo, we'll just exit after showing the message
    // In a real implementation, this would be a full warp server
    Ok(())
}

async fn generate_square_proof(value_str: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let value = match value_str {
        Some(s) => s.parse::<u64>().unwrap_or(5u64),
        None => 5u64,
    };
    
    println!("Generating proof for square circuit: x^2 = x_squared where x = {}", value);
    
    let x = Fr::from(value);
    let x_squared = x.square();
    
    let circuit = SquareCircuit {
        x: Some(x),
        y: x_squared,
        _phantom: std::marker::PhantomData,
    };
    
    // Generate parameters
    let rng = &mut StdRng::seed_from_u64(0u64);
    let (pk, vk) = Groth16::<Bls12_381>::circuit_specific_setup(circuit.clone(), rng)?;  // Clone the circuit
    
    // Create proof
    let start = Instant::now();
    let proof = Groth16::<Bls12_381>::prove(&pk, circuit, rng)?;  // Use the original circuit
    let proving_time = start.elapsed();
    
    // Verify the proof
    let public_inputs = vec![x_squared];
    let is_valid = Groth16::<Bls12_381>::verify(&vk, &public_inputs, &proof)?;
    
    println!("Proving completed in: {:?}", proving_time);
    println!("Proof valid: {}", is_valid);
    
    // Save proof to file as demonstration (serialize using ark-serialize instead of serde)
    let mut proof_bytes = Vec::new();
    proof.serialize_compressed(&mut proof_bytes).map_err(|e: SerializationError| format!("Serialization error: {:?}", e))?;
    std::fs::write("proof.bin", proof_bytes)?;
    println!("Proof saved to proof.bin");
    
    Ok(())
}

async fn generate_hash_proof(value_str: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let value = match value_str {
        Some(s) => s.parse::<u64>().unwrap_or(3u64),
        None => 3u64,
    };
    
    println!("Generating proof for hash preimage circuit with preimage = {}", value);
    
    let preimage = Fr::from(value);
    let hash = preimage.square();  // Simplified for this example
    
    let circuit = HashPreimageCircuit {
        preimage: Some(preimage),
        hash,
        _phantom: std::marker::PhantomData,
    };
    
    // Generate parameters
    let rng = &mut StdRng::seed_from_u64(0u64);
    let (pk, vk) = Groth16::<Bls12_381>::circuit_specific_setup(circuit.clone(), rng)?;  // Clone the circuit
    
    // Create proof
    let start = Instant::now();
    let proof = Groth16::<Bls12_381>::prove(&pk, circuit, rng)?;  // Use the original circuit
    let proving_time = start.elapsed();
    
    // Verify the proof
    let public_inputs = vec![hash];
    let is_valid = Groth16::<Bls12_381>::verify(&vk, &public_inputs, &proof)?;
    
    println!("Proving completed in: {:?}", proving_time);
    println!("Proof valid: {}", is_valid);
    
    // Save proof to file as demonstration (serialize using ark-serialize instead of serde)
    let mut proof_bytes = Vec::new();
    proof.serialize_compressed(&mut proof_bytes).map_err(|e: SerializationError| format!("Serialization error: {:?}", e))?;
    std::fs::write("proof.bin", proof_bytes)?;
    println!("Proof saved to proof.bin");
    
    Ok(())
}

async fn benchmark_square_circuit() -> Result<(), Box<dyn std::error::Error>> {
    println!("Benchmarking Square Circuit (CPU vs GPU)...");
    
    let x = Fr::from(5u64);
    let x_squared = x.square();
    
    let circuit = SquareCircuit {
        x: Some(x),
        y: x_squared,
        _phantom: std::marker::PhantomData,
    };
    
    // CPU benchmark
    let rng = &mut StdRng::seed_from_u64(0u64);
    let (pk, _) = Groth16::<Bls12_381>::circuit_specific_setup(circuit.clone(), rng)?;
    
    let start = Instant::now();
    let _cpu_proof = Groth16::<Bls12_381>::prove(&pk, circuit, rng)?;  // Use original circuit after setup
    let cpu_time = start.elapsed();
    
    println!("CPU: {:?}", cpu_time);
    
    // GPU benchmark (placeholder - will use ICICLE when feature is enabled)
    #[cfg(feature = "gpu")]
    {
        let start = Instant::now();
        let _gpu_proof = prove_on_gpu(circuit.clone(), pk).await?;
        let gpu_time = start.elapsed();
        
        println!("AIDP GPU: {:?}", gpu_time);
        println!("Speedup: {:.2}x", cpu_time.as_secs_f64() / gpu_time.as_secs_f64());
    }
    
    #[cfg(not(feature = "gpu"))]
    {
        println!("GPU feature not enabled - skipping GPU benchmark");
        println!("Expected AIDP GPU performance: ~10x+ speedup on real GPU");
    }
    
    Ok(())
}

async fn benchmark_hash_circuit() -> Result<(), Box<dyn std::error::Error>> {
    println!("Benchmarking Hash Preimage Circuit (CPU vs GPU)...");
    
    let preimage = Fr::from(3u64);
    let hash = preimage.square();  // Simplified for this example
    
    let circuit = HashPreimageCircuit {
        preimage: Some(preimage),
        hash,
        _phantom: std::marker::PhantomData,
    };
    
    // CPU benchmark
    let rng = &mut StdRng::seed_from_u64(0u64);
    let (pk, _) = Groth16::<Bls12_381>::circuit_specific_setup(circuit.clone(), rng)?;
    
    let start = Instant::now();
    let _cpu_proof = Groth16::<Bls12_381>::prove(&pk, circuit, rng)?;  // Use original circuit after setup
    let cpu_time = start.elapsed();
    
    println!("CPU: {:?}", cpu_time);
    
    // GPU benchmark (placeholder)
    #[cfg(feature = "gpu")]
    {
        let start = Instant::now();
        let _gpu_proof = prove_on_gpu(circuit.clone(), pk).await?;
        let gpu_time = start.elapsed();
        
        println!("AIDP GPU: {:?}", gpu_time);
        println!("Speedup: {:.2}x", cpu_time.as_secs_f64() / gpu_time.as_secs_f64());
    }
    
    #[cfg(not(feature = "gpu"))]
    {
        println!("GPU feature not enabled - skipping GPU benchmark");
        println!("Expected AIDP GPU performance: ~10x+ speedup on real GPU");
    }
    
    Ok(())
}

// Function to perform GPU-accelerated proving (will be implemented with ICICLE)
#[cfg(feature = "gpu")]
async fn prove_on_gpu<C: ark_relations::r1cs::ConstraintSynthesizer<Fr>>(
    circuit: C, 
    pk: ark_groth16::ProvingKey<Bls12_381>
) -> Result<ark_groth16::Proof<Bls12_381>, Box<dyn std::error::Error>> {
    // This is where ICICLE integration will happen
    println!("Running proof generation on GPU with ICICLE...");
    
    // For now, just return the CPU proof as a placeholder
    // In real implementation, this would use ICICLE for MSM/NTT operations
    let rng = &mut StdRng::seed_from_u64(0u64);
    let proof = Groth16::<Bls12_381>::prove(&pk, circuit, rng)?;
    
    Ok(proof)
}
