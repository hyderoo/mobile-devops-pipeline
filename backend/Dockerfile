FROM rust:1-slim AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /app/target/release/ledger-api /ledger-api
ENV PORT=8080
EXPOSE 8080
ENTRYPOINT ["/ledger-api"]
