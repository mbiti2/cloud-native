FROM rust:1.82 as builder
WORKDIR /usr/src/app
COPY . .
RUN cargo install --path .
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libpq-dev && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/cargo/bin/todo-api /usr/local/bin/todo-api
ENV DATABASE_URL=postgres://postgres:secret@pg:5432/todo
ENV JWT_SECRET=supersecretkey
CMD ["todo-api"]