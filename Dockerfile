FROM rust:latest

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY . .

RUN cargo build --release

RUN cp target/release/navigator /usr/local/bin/navigator

ENTRYPOINT ["navigator"]