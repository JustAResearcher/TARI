use tari_common::configuration::Network;
use tari_common_types::tari_address::TariAddress;
use tari_crypto::keys::PublicKey;
use tari_crypto::ristretto::RistrettoPublicKey;
fn main() {
    let mut rng = rand::thread_rng();
    let (_, pk1) = RistrettoPublicKey::random_keypair(&mut rng);
    let (_, pk2) = RistrettoPublicKey::random_keypair(&mut rng);
    let addr = TariAddress::new_dual_address(pk1.into(), pk2.into(), Network::LocalNet, None);
    println!("{}", addr.to_base58());
}
