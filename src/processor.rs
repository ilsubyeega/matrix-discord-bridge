use ruma::OwnedTransactionId;

pub enum ProcessorRequest {
    /// Send a ping to the Matrix homeserver.
    /// Returns the duration it took to complete the ping.
    SendPing(Option<OwnedTransactionId>),
    /// Initialize new matrix user for discord user.
    /// Content is discord user id(snowflake).
    RegisterDiscordUser(String)
}