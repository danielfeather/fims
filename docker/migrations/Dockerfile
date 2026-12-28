FROM rust:1.101.1@sha256:f011e4a8eead1964d8547901334557509b63fb7510bfca00b49b691165197e01

WORKDIR /root

COPY ./migrations ./migrations

RUN cargo install sqlx-cli --no-default-features --features=postgres,native-tls

CMD [ "sqlx", "migrate", "run" ]