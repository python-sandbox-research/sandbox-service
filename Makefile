.PHONY: up test build

up:
	python3 -m guest.vm prepare all
	docker compose up -d --wait

test: up
	python3 -m unittest discover -s tests/python
	docker compose exec -T worker cargo test --locked -p sandbox-framework
	docker compose exec -T app cargo test --locked -p sandbox-api -- --include-ignored
	docker compose exec -T worker cargo test --locked -p sandbox-worker -- --include-ignored
	python3 -m guest.vm check all

build:
	docker compose -f compose.yaml -f build/compose.yaml build firecracker
	python3 -m build.images all
