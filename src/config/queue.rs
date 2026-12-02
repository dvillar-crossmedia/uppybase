use laravel::config::queue::{Queue, RedisQueue};
use laravel::config::{self, Env};
use laravel::prelude::*;

#[config::section]
fn queue(env: &Env) -> Queue {
    let mut queue = Queue::from_env(env);

    // Blocking on Redis hands a check to a worker the moment it is queued, instead of on its next poll...
    queue.add_connection("redis", RedisQueue::from_env(env).block_for(5.seconds()));

    queue
}
