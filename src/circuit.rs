use ark_ff::PrimeField;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;
use std::marker::PhantomData;

// A simple example circuit: proving knowledge of x such that x^2 = y
#[derive(Clone)]
pub struct SquareCircuit<F: PrimeField> {
    pub x: Option<F>,  // private input
    pub y: F,          // public input
    pub _phantom: PhantomData<F>,
}

impl<F: PrimeField> ConstraintSynthesizer<F> for SquareCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        // Allocate private witness
        let x_var = cs.new_witness_variable(|| {
            self.x.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        // Allocate public input
        let y_var = cs.new_input_variable(|| Ok(self.y))?;
        
        // Constraint: x * x = y
        cs.enforce_constraint(
            lc!() + x_var,
            lc!() + x_var,
            lc!() + y_var,
        )?;
        
        Ok(())
    }
}

// A more complex example: proving knowledge of preimage to a simple hash (simulated)
#[derive(Clone)]
pub struct HashPreimageCircuit<F: PrimeField> {
    pub preimage: Option<F>,  // private input
    pub hash: F,              // public input (target hash)
    pub _phantom: PhantomData<F>,
}

impl<F: PrimeField> ConstraintSynthesizer<F> for HashPreimageCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        // Allocate private witness (preimage)
        let preimage_var = cs.new_witness_variable(|| {
            self.preimage.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        // Allocate public input (hash)
        let hash_var = cs.new_input_variable(|| Ok(self.hash))?;
        
        // Constraint: preimage * preimage = hash (simplified)
        cs.enforce_constraint(
            lc!() + preimage_var,
            lc!() + preimage_var,
            lc!() + hash_var,
        )?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_ff::Field;
    use ark_groth16::{Groth16, Proof};
    use ark_bls12_381::{Bls12_381, Fr};
    use ark_relations::r1cs::ConstraintSystem;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn test_square_circuit() {
        let rng = &mut StdRng::seed_from_u64(0u64);
        
        // Valid case: 3^2 = 9
        let x = Fr::from(3u32);
        let y = x.square(); // 9
        
        let circuit = SquareCircuit {
            x: Some(x),
            y,
            _phantom: PhantomData,
        };
        
        let cs = ConstraintSystem::new_ref();
        circuit.generate_constraints(cs.clone()).unwrap();
        
        assert!(cs.is_satisfied().unwrap());
    }
    
    #[test]
    fn test_hash_preimage_circuit() {
        let rng = &mut StdRng::seed_from_u64(0u64);
        
        // Valid case for our simplified hash
        let preimage = Fr::from(3u32);
        let hash = preimage.square(); // 9
        
        let circuit = HashPreimageCircuit {
            preimage: Some(preimage),
            hash,
            _phantom: PhantomData,
        };
        
        let cs = ConstraintSystem::new_ref();
        circuit.generate_constraints(cs.clone()).unwrap();
        
        assert!(cs.is_satisfied().unwrap());
    }
}