# OpenSubsonic API Specification: Internet Radio

> Source: [opensubsonic.netlify.app](https://opensubsonic.netlify.app/docs/) — extracted from offline mirror

---

## `createinternetradiostation`

# createInternetRadioStation
Adds a new internet radio station.
##### Categories:

- Internet Radio


`http://your-server/rest/createInternetRadioStation` Since 1.16.0


Adds a new internet radio station. Only users with admin privileges are allowed to call this method.

### Parameters

 | Parameter | Req. | OpenS. | Default | Comment
 | `streamUrl` | Yes |  |  | The stream URL for the station.
 | `name` | Yes |  |  | The user-defined name for the station.
 | `homepageUrl` | No |  |  | The home page URL for the station.

### Example
`http://your-server/rest/createInternetRadioStation.view?streamUrl=url&name=radio&u=demo&p=demo&v=1.13.0&c=AwesomeClientName&f=json`
### Result


An empty `subsonic-response` element on success.

- 
Example:
- 
OpenSubsonic
- 
Subsonic

```

```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1",
    "type": "AwesomeServerName",
    "serverVersion": "0.1.3 (tag)",
    "openSubsonic": true
  }
}
```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1"
  }
}
```

---

## `deleteinternetradiostation`

# deleteInternetRadioStation
Deletes an existing internet radio station.
##### Categories:

- Internet Radio


`http://your-server/rest/deleteInternetRadioStation` Since 1.16.0


Deletes an existing internet radio station. Only users with admin privileges are allowed to call this method.

### Parameters

 | Parameter | Req. | OpenS. | Default | Comment
 | `id` | Yes |  |  | The ID for the station.

### Example
`http://your-server/rest/deleteInternetRadioStation.view?id=123&u=demo&p=demo&v=1.13.0&c=AwesomeClientName&f=json`
### Result


An empty `subsonic-response` element on success.

- 
Example:
- 
OpenSubsonic
- 
Subsonic

```

```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1",
    "type": "AwesomeServerName",
    "serverVersion": "0.1.3 (tag)",
    "openSubsonic": true
  }
}
```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1"
  }
}
```

---

## `getinternetradiostations`

# getInternetRadioStations
Returns all internet radio stations.
##### Categories:

- Internet Radio


`http://your-server/rest/getInternetRadioStations` Since 1.9.0


Returns all internet radio stations. Takes no extra parameters.

### Parameters


Takes no extra parameters.

### Example
`http://your-server/rest/getInternetRadioStations.view?u=demo&p=demo&v=1.13.0&c=AwesomeClientName&f=json`
### Result


A `subsonic-response` element with a nested `internetRadioStations` element on success.

- 
Example:
- 
OpenSubsonic
- 
Subsonic

```

```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1",
    "type": "AwesomeServerName",
    "serverVersion": "0.1.3 (tag)",
    "openSubsonic": true,
    "internetRadioStations": {
      "internetRadioStation": [
        {
          "id": "1",
          "name": "HBR1.com - Dream Factory",
          "streamUrl": "http://ubuntu.hbr1.com:19800/ambient.aac",
          "homepageUrl": "http://www.hbr1.com/"
        },
        {
          "id": "2",
          "name": "HBR1.com - I.D.M. Tranceponder",
          "streamUrl": "http://ubuntu.hbr1.com:19800/trance.ogg",
          "homepageUrl": "http://www.hbr1.com/"
        },
        {
          "id": "3",
          "name": "4ZZZ Community Radio",
          "streamUrl": "https://stream.4zzz.org.au:9200/4zzz",
          "homepageUrl": "https://4zzzfm.org.au"
        }
      ]
    }
  }
}
```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1",
    "internetRadioStations": {
      "internetRadioStation": [
        {
          "id": "1",
          "name": "HBR1.com - Dream Factory",
          "streamUrl": "http://ubuntu.hbr1.com:19800/ambient.aac",
          "homepageUrl": "http://www.hbr1.com/"
        },
        {
          "id": "2",
          "name": "HBR1.com - I.D.M. Tranceponder",
          "streamUrl": "http://ubuntu.hbr1.com:19800/trance.ogg",
          "homepageUrl": "http://www.hbr1.com/"
        },
        {
          "id": "3",
          "name": "4ZZZ Community Radio",
          "streamUrl": "https://stream.4zzz.org.au:9200/4zzz",
          "homepageUrl": "https://4zzzfm.org.au"
        }
      ]
    }
  }
}
```

 | Field | Type | Req. | OpenS. | Details
 | `internetRadioStations` | `internetRadioStations` | Yes |  | The radio stations

---

## `updateinternetradiostation`

# updateInternetRadioStation
Updates an existing internet radio station.
##### Categories:

- Internet Radio


`http://your-server/rest/updateInternetRadioStation` Since 1.16.0


Updates an existing internet radio station. Only users with admin privileges are allowed to call this method.

### Parameters

 | Parameter | Req. | OpenS. | Default | Comment
 | `id` | Yes |  |  | The ID of the station.
 | `streamUrl` | Yes |  |  | The stream URL for the station.
 | `name` | Yes |  |  | The user-defined name for the station.
 | `homepageUrl` | No |  |  | The home page URL for the station.

### Example
`http://your-server/rest/updateInternetRadioStation.view?id=123&streamUrl=url&name=test&u=demo&p=demo&v=1.13.0&c=AwesomeClientName&f=json`
### Result


An empty `subsonic-response` element on success.

- 
Example:
- 
OpenSubsonic
- 
Subsonic

```

```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1",
    "type": "AwesomeServerName",
    "serverVersion": "0.1.3 (tag)",
    "openSubsonic": true
  }
}
```

```
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1"
  }
}
```

---

