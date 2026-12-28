FROM rust:1.101-alpine3.25@sha256:9e01e2262610f9bd0fb7b5c1eb7306e2312c23d80443eeee8aff10445d0159e6 AS rust

WORKDIR /build

COPY Cargo.toml Cargo.lock /build/
COPY src /build/src

RUN cargo build --release

FROM denoland/deno:2.7.14 AS deno

WORKDIR /build

COPY deno.json deno.lock styles.scss vite.config.ts ./
COPY client ./client

RUN deno run build

FROM alpine:3.23

WORKDIR /opt/fims

COPY --from=rust /build/target/release/fims .
COPY views ./views
COPY --from=deno /build/public ./public

CMD [ "./fims" ]