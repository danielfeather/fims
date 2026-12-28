FROM rust:1.101.1 AS rust

COPY --from=denoland/deno:bin-2.7.14 /deno /usr/local/bin/deno

WORKDIR /opt/fims

RUN apt-get update && \
    apt-get install -y ca-certificates

CMD [ "/usr/local/bin/deno", "run", "dev" ]