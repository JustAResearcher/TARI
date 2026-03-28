use tari_common::configuration::Network;
use tari_common_types::tari_address::TariAddress;
use tari_common_types::types::{PublicKey, CompressedKey};
use tari_crypto::keys::PublicKey as PublicKeyTrait;

fn main() {
    let mut rng = rand::rng();
    let (_, view_key) = PublicKey::random_keypair(&mut rng);
    let (_, spend_key) = PublicKey::random_keypair(&mut rng);
    let vk: CompressedKey = CompressedKey::from(view_key);
    let sk: CompressedKey = CompressedKey::from(spend_key);
    let address = TariAddress::new_dual_address_with_default_features(
        vk,
        sk,
        Network::LocalNet,
    ).unwrap();
    println!("{}", address.to_base58());
}
