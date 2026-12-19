.PHONY: up test build

up: build
	docker compose up -d --wait --force-recreate app outbox-poller worker

test: up
	cd vm-manager && python3 -m unittest discover -s tests/python
	docker compose run --rm --no-deps -T compiler cargo test --locked -p sandbox-framework
	docker compose run --rm --no-deps -T test-api
	docker compose run --rm --no-deps -T test-worker

build:
	docker compose run --rm --no-deps -T binaries
