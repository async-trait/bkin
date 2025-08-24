pub mod packet;
pub mod peer;

#[cfg(test)]
mod test {
    use crate::peer::Peer;

    #[test]
    fn connect() {
        let (sender, receiver) = Peer::builder()
            .max_connections(16)
            .max_incoming_connections(16)
            .build();

        sender.send(&[]);

        std::thread::spawn(move || {
            loop {
                let Ok(packet) = receiver.recv() else {
                    break;
                };

                match packet {
                    Some(packet) => {}
                    None => {}
                }
            }
        });
    }
}
