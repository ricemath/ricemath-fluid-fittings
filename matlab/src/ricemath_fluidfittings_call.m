function [result, err] = ricemath_fluidfittings_call(outputs, name, varargin)
    % Call the MEX gateway after expanding compatible input arrays.
    % Copyright (c) 2026 Kevin J. Rice
    shape = zeros(1, 1);
    precision = 'double';
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            if any(cellfun(@isstruct, varargin))
                [result, err] = ricemath_fluidfittings_mex(name, varargin{:});
                err = report(outputs, name, err);
                warn_near_limit(name, result, err);
                return
            end
            error('ricemath:fluidfittings:invalid_input', ...
                  'Inputs must be full real floating arrays');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
        if isa(value, 'single')
            precision = 'single';
        end
    end
    for index = 1:numel(varargin)
        varargin{index} = cast(bsxfun(@plus, varargin{index}, shape), precision);
    end
    [result, err] = ricemath_fluidfittings_mex(name, varargin{:});
    err = report(outputs, name, err);
end

function err = report(outputs, ~, err)
    % Add the message to a C error and raise it when one output was requested.
    if ~isempty(err)
        words = strrep(err.kind_name, '_', ' ');
        if isempty(err.field)
            err.message = sprintf('%s: %s', words, err.reason);
        else
            err.message = sprintf('%s %s: %s', words, err.field, err.reason);
        end
        if outputs < 2
            error(['ricemath:fluidfittings:', err.kind_name], '%s', err.message);
        end
    end
end

function warn_near_limit(name, result, err)
    % Warn when a measured result lies near a limit or a seam of its inputs.
    if isempty(err) && isstruct(result) && ~isempty(result.near_limit)
        warning('ricemath:fluidfittings:near_limit', '%s: near_limit input %s', ...
                name, result.near_limit);
    end
end
