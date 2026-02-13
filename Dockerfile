FROM rust:1.93-slim-trixie AS build

WORKDIR /app

RUN cargo init

COPY Cargo.toml /app/
COPY Cargo.lock /app/

RUN cargo build --release

COPY src /app/src
RUN touch /app/src/main.rs

RUN cargo build --release

FROM debian:trixie-slim

COPY --from=build /app/target/release/fittable /app/fittable

CMD "/app/fittable"
