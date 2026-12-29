FROM rust:1.101@sha256:2224790c676c9ad5e925e4c6af708255245cc7d102c00ed2d7796d94ab95dfe3 AS rust

COPY --from=denoland/deno:bin-2.7.14 /deno /usr/local/bin/deno

WORKDIR /opt/fims

RUN apt-get update && \
    apt-get install -y ca-certificates

CMD [ "/usr/local/bin/deno", "run", "dev" ]