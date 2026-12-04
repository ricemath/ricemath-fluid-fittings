function [result, err] = ricemath_fluidfittings_call(outputs, name, varargin)
    % Call the MEX gateway after expanding compatible input arrays.
    % Copyright (c) 2026 Kevin J. Rice
    shape = zeros(1, 1);
    precision = 'double';
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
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
