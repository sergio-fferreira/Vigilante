FROM rust:1.98.0

WORKDIR /app

COPY src ./src
COPY migrations ./migrations
COPY Cargo.toml ./
COPY Cargo.lock ./

RUN cargo build --locked

CMD ["/app/target/debug/sergioferreira-vigilante-app"]
