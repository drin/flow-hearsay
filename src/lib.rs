pub mod skyproto {
  pub mod substrait {
    include!(concat!(env!("OUT_DIR"), "/skyproto.substrait.rs"));

    pub mod extensions {
      include!(concat!(env!("OUT_DIR"), "/skyproto.substrait.extensions.rs"));
    }
  }

  pub mod mohair {
    include!(concat!(env!("OUT_DIR"), "/skyproto.mohair.rs"));
  }
}
