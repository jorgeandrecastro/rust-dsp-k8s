# Utilise une version récente (1.85+) pour supporter l'Edition 2024
FROM rust:1.85-slim AS builder
WORKDIR /usr/src/app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /usr/src/app/target/release/rust-dsp-k8s /usr/local/bin/dsp-engine
EXPOSE 9898
CMD ["dsp-engine"]