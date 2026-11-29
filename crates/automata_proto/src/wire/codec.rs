use crate::wire::{Message, WireError};

pub fn encode(message: &Message) -> Result<Vec<u8>, WireError> {
    kindred_wire::encode(message)
}

pub fn decode(bytes: &[u8]) -> Result<Message, WireError> {
    kindred_wire::decode(bytes)
}
