.PHONY: up test build

up:
	python3 -m guest.vm prepare all
	docker compose run --rm --no-deps -T binaries
	docker compose up -d --wait --force-recreate app outbox-poller worker

test: up
	python3 -m unittest discover -s tests/python
	docker compose run --rm --no-deps -T compiler cargo test --locked -p sandbox-framework
	docker compose run --rm --no-deps -T test-api
	docker compose run --rm --no-deps -T test-worker
	python3 -m guest.vm check all

build:
	docker compose -f compose.yaml -f build/compose.yaml build firecracker
	python3 -m build.images all
