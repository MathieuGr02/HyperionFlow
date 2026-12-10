from ast import arg
from math import exp
import json
from math import isclose
import os
from random import random
from threading import Thread
from time import sleep

from kafka import KafkaProducer, KafkaConsumer
from queue import Queue

def producer(produced_items: Queue):
    CURRENT_KEY = 0

    producer = KafkaProducer(
        bootstrap_servers=os.environ["KAFKA_BOOTSTRAP_SERVERS"],
        key_serializer=lambda key: key.encode("utf-8"),
        value_serializer=lambda value: json.dumps(value).encode("utf-8"),
    )

    while True:
        key, value = str(CURRENT_KEY), {"id": CURRENT_KEY, "value": random()}

        try:
            producer.send("test_in", key=key, value=value).get(timeout=10)
        except Exception as e:
            print(f"Error producing message {e}")

        CURRENT_KEY += 1
        print(f"Adding produced message {(key, value)}")
        produced_items.put((key, value))
        sleep(0.1)

def consumer(consumed_items: Queue):
    def key_decode(item) -> str:
        if item is None:
            return ""
        return item.decode("utf-8")

    consumer = KafkaConsumer("test_out", bootstrap_servers=os.environ["KAFKA_BOOTSTRAP_SERVERS"], key_deserializer=key_decode, value_deserializer=lambda value: json.loads(value.decode("utf-8")), auto_offset_reset="earliest", enable_auto_commit=True)

    for msg in consumer:
        print(f"Adding consumed message {msg}")
        consumed_items.put((msg.key, msg.value))

def verifier(produced_items: Queue, consumed_items: Queue):
    expected = {}
    received = {}

    while True:
        while not produced_items.empty():
            key, value = produced_items.get()
            expected[value["id"]] = value

        while not consumed_items.empty():
            key, value = consumed_items.get()
            received[value["id"]] = value

        for item_id in list(expected.keys() & received.keys()):
            produced = expected.pop(item_id)
            consumed = received.pop(item_id)

            correct_map = isclose(
                exp(produced["value"]),
                consumed["value"],
                rel_tol=1e-9,
            )

            print(
                f"CHECKING RECORD {item_id} | "
                f"CORRECT MAP: {correct_map}"
            )

        sleep(0.1)

if __name__ == "__main__":
    produced_items = Queue()
    consumed_items = Queue()

    print("Creating threads")
    producer_thread = Thread(target=producer, args=(produced_items,))
    consumer_thread = Thread(target=consumer, args=(consumed_items,))
    #verifier_thread = Thread(target=verifier, args=(produced_items, consumed_items))

    print("Starting threads")
    producer_thread.start()
    consumer_thread.start()
    #verifier_thread.start()

    producer_thread.join()
    consumer_thread.join()
    #verifier_thread.join()

    print("Done")
