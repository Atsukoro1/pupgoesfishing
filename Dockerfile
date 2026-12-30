# Builds the game for the browser and the server, then keeps only what runs.
FROM rust:1-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown
WORKDIR /game
COPY . .
RUN sh build.sh

FROM debian:bookworm-slim
# Saved games live in /data, which has to be a volume.
RUN mkdir /data
WORKDIR /game
COPY --from=build /game/target/release/pup-server ./
COPY --from=build /game/web web
ENV PUP_ADDR=0.0.0.0:8080 PUP_DB=/data/pup.db PUP_WEB=/game/web
EXPOSE 8080
VOLUME /data
CMD ["./pup-server"]
