# TODO: a registristrar which watould store in its cacheation function that takes a client-id and the object id

# -> hits the directory service and gets the right address
# -> does a websocket connection on that address
# -> on failure -> tries again after a couple of seconds (network blip), contacts the directory again (the registrar is done), so that director will give a new regitrar to connect to
# -> on success
# -> create a digest of registratrations on both client and registrar side if not available
# -> cache the right ip address locally
# -> send a regisration request (client_id + object_id) with the digest/checksum
# -> if the local and remote checksum doesn't match -> the registrar asks the client to send all its registrations to it and the registrar will rebuild its state

# -> if it matches, then it adds it to the registrar map client-id -> [object-ids....]
# -> the registrar would then push it to the propagator
# -> when the interval for propagation comes, the directory is hit, the right matcher is picked and cached
# -> then a rpc call is done for that matcher, with this client and object id
# -> the matcher would then add it to its map of object_id -> [client_ids]
# -> if the object already exists with an id in the matcher, then the id is sent to the registrar which would store in its cache
# -> the registrar confirms registration in the websocket tunnel, and the registrationstatuchanged (object_id) callback is executed on client
# -> in case of failure, the registrationFailure(oject_id, isTransient) callback is executed instead
# -> periodic heartbeat for every 20 minutes (configurable)
